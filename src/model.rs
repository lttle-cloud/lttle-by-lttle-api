use serde::Deserialize;
use sqlx::types::time::OffsetDateTime;

#[derive(sqlx::Type, Debug, Clone, PartialEq, Eq)]
#[sqlx(type_name = "job_status", rename_all = "lowercase")] // ← must match SQL
pub enum JobStatus {
    Pending,
    Printing,
    Done,
}

#[derive(sqlx::Type, Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub id: i32,
    pub author: String,
    pub created_at: OffsetDateTime,
    pub text: String,
    pub status: JobStatus,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JobCreateInput {
    pub author: String,
    pub text: String,
}
