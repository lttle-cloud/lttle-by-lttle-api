use anyhow::{Result, bail};
use chrono::DateTime;
use chrono_tz::Europe;

use crate::{
    model::JobStatus,
    print_proto::{PrintCmd, TextAlign, compile_print_commands, serialize},
    repository::Repository,
};

mod id {
    pub const DEV_READY: u8 = 0x01;
    pub const DEV_FINISHED: u8 = 0x02;

    pub const SERVER_ACK: u8 = 0x04;
    pub const SERVER_START_JOB: u8 = 0x05;
    pub const SERVER_QUEUE_EMPTY: u8 = 0x06;
}

#[derive(Debug)]
enum DeviceMessage {
    Ready,
    Finished { job: u32 },
}

#[derive(Debug)]
enum ServerMessage {
    Ack,
    StartJob { job: u32, commands: Vec<PrintCmd> },
    QueueEmpty,
}

impl DeviceMessage {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            bail!("Received empty device message");
        }

        let msg_id = bytes[0];
        match msg_id {
            id::DEV_READY => Ok(DeviceMessage::Ready),
            id::DEV_FINISHED => {
                let job_id = u32::from_le_bytes(bytes[1..5].try_into()?);
                Ok(DeviceMessage::Finished { job: job_id })
            }
            _ => Err(anyhow::anyhow!("Unknown device message ID: {}", msg_id)),
        }
    }
}

impl ServerMessage {
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buffer = vec![];

        match self {
            ServerMessage::Ack => {
                buffer.push(id::SERVER_ACK);
            }
            ServerMessage::StartJob { job, commands } => {
                buffer.push(id::SERVER_START_JOB);
                buffer.extend_from_slice(&job.to_le_bytes());
                buffer.extend_from_slice(&serialize(commands));
            }
            ServerMessage::QueueEmpty => {
                buffer.push(id::SERVER_QUEUE_EMPTY);
            }
        };

        Ok(buffer)
    }
}

pub async fn handle_device_message(message: Vec<u8>, repo: Repository) -> Result<Vec<u8>> {
    let device_message = DeviceMessage::from_bytes(&message)?;

    let server_msg = 'server_res: {
        match device_message {
            DeviceMessage::Ready => {
                println!("Received device ready message");
                let Ok(Some(job)) = repo.jobs().get_next_job().await else {
                    break 'server_res ServerMessage::QueueEmpty;
                };

                let Some(created_at) = DateTime::from_timestamp_micros(
                    (job.created_at.unix_timestamp() * 1_000_000) as i64,
                ) else {
                    break 'server_res ServerMessage::QueueEmpty;
                };
                let local = created_at.with_timezone(&Europe::Berlin);

                let mut print_cmds = vec![];

                print_cmds.push(PrintCmd::Align(TextAlign::Right));
                print_cmds.push(PrintCmd::Invert(true));
                print_cmds.push(PrintCmd::Print(format!(
                    "  -- {}  ",
                    job.author.to_lowercase()
                )));
                print_cmds.push(PrintCmd::NewLine);
                print_cmds.push(PrintCmd::Invert(false));
                print_cmds.push(PrintCmd::Align(TextAlign::Left));

                print_cmds.extend(compile_print_commands(&job.text.trim()).into_iter().rev());

                print_cmds.push(PrintCmd::NewLine);
                print_cmds.push(PrintCmd::NewLine);

                print_cmds.push(PrintCmd::Invert(true));

                let time_str = local.format("%-I:%M %P").to_string(); // %-I no-pad 12 h, %P am/pm
                print_cmds.push(PrintCmd::Print(format!("  {time_str}  ")));
                print_cmds.push(PrintCmd::NewLine);

                let date_str = local.format("%-d %b %Y").to_string().to_lowercase();
                print_cmds.push(PrintCmd::Print(format!("  {date_str}  ")));
                print_cmds.push(PrintCmd::NewLine);

                print_cmds.push(PrintCmd::Invert(false));

                print_cmds.push(PrintCmd::NewLine);
                print_cmds.push(PrintCmd::NewLine);

                print_cmds.push(PrintCmd::End);

                println!("Starting print with cmds: {:#?}", print_cmds);

                ServerMessage::StartJob {
                    job: job.id as u32,
                    commands: print_cmds,
                }
            }
            DeviceMessage::Finished { job } => {
                println!("Device finished job {}", job);
                let Ok(_) = repo
                    .jobs()
                    .update_job_status(job as i32, JobStatus::Done)
                    .await
                else {
                    bail!("Failed to update job status");
                };

                ServerMessage::Ack
            }
        }
    };

    println!("Sending message to device: {:?}", server_msg);

    server_msg.to_bytes()
}
