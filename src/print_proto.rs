const LINE_LIMIT: usize = 32;

#[derive(Debug, PartialEq)]
pub enum PrintCmd {
    Print(String),
    NewLine,
    Invert(bool), // `true` = white-on-black
    Align(TextAlign),
    End,
}

#[derive(Debug, PartialEq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

mod id {
    pub const PRINT: u8 = 1;
    pub const NEWLINE: u8 = 2;
    pub const INVERT_ON: u8 = 3;
    pub const INVERT_OFF: u8 = 4;
    pub const ALIGN_LEFT: u8 = 5;
    pub const ALIGN_CENTER: u8 = 6;
    pub const ALIGN_RIGHT: u8 = 7;
    pub const END: u8 = 8;
}

pub fn compile_print_commands(input: &str) -> Vec<PrintCmd> {
    let mut cmds = Vec::new();
    let mut line = String::new();
    let mut word = String::new();

    #[inline]
    fn flush_word(word: &mut String, line: &mut String, cmds: &mut Vec<PrintCmd>) {
        if word.is_empty() {
            return;
        }

        let wlen = word.len();
        let needed = if line.is_empty() {
            wlen
        } else {
            line.len() + 1 + wlen
        };

        if needed > LINE_LIMIT && !line.is_empty() {
            cmds.push(PrintCmd::Print(std::mem::take(line)));
            cmds.push(PrintCmd::NewLine);
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
        word.clear();
    }

    for ch in input.chars() {
        match ch {
            '\n' => {
                flush_word(&mut word, &mut line, &mut cmds);
                if !line.is_empty() {
                    cmds.push(PrintCmd::Print(std::mem::take(&mut line)));
                }
                cmds.push(PrintCmd::NewLine);
            }
            c if c.is_ascii_whitespace() => {
                flush_word(&mut word, &mut line, &mut cmds);
            }
            c if c.is_ascii() && !c.is_ascii_control() => {
                word.push(c);
            }
            _ => {
                flush_word(&mut word, &mut line, &mut cmds);
            }
        }
    }

    flush_word(&mut word, &mut line, &mut cmds);
    if !line.is_empty() {
        cmds.push(PrintCmd::Print(line));
    }

    cmds
}

pub fn serialize(cmds: &[PrintCmd]) -> Vec<u8> {
    use id::*;
    let mut out = Vec::<u8>::new();

    for cmd in cmds {
        match cmd {
            PrintCmd::Print(text) => {
                for chunk in text.as_bytes().chunks(255) {
                    out.push(PRINT);
                    out.push(chunk.len() as u8); // len
                    out.extend_from_slice(chunk); // data
                }
            }
            PrintCmd::NewLine => out.push(NEWLINE),
            PrintCmd::Invert(true) => out.push(INVERT_ON),
            PrintCmd::Invert(false) => out.push(INVERT_OFF),
            PrintCmd::Align(TextAlign::Left) => out.push(ALIGN_LEFT),
            PrintCmd::Align(TextAlign::Center) => out.push(ALIGN_CENTER),
            PrintCmd::Align(TextAlign::Right) => out.push(ALIGN_RIGHT),
            PrintCmd::End => out.push(END),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_compile_and_serialize() {
        let txt = "Hi @Rust!\n42#\u{1F600}👍 wow my cow is very old my \
                   friend you know! how about that\n\n\nhi mom!";

        let mut cmds = compile_print_commands(txt);
        let expected_cmds = vec![
            PrintCmd::Print("Hi @Rust!".into()),
            PrintCmd::NewLine,
            PrintCmd::Print("42# wow my cow is very old my".into()),
            PrintCmd::NewLine,
            PrintCmd::Print("friend you know! how about that".into()),
            PrintCmd::NewLine,
            PrintCmd::NewLine,
            PrintCmd::NewLine,
            PrintCmd::Print("hi mom!".into()),
        ];
        assert_eq!(cmds, expected_cmds);

        cmds.push(PrintCmd::Invert(true));
        cmds.push(PrintCmd::Print("hi mom 2!".into()));
        cmds.push(PrintCmd::Invert(false));

        let bin = serialize(&cmds);
        let expected_bin: Vec<u8> = vec![
            /* Print "Hi @Rust!" */
            1, 9, b'H', b'i', b' ', b'@', b'R', b'u', b's', b't', b'!', /* NL */ 2,
            /* Print "42# wow my cow is very old my" */
            1, 29, b'4', b'2', b'#', b' ', b'w', b'o', b'w', b' ', b'm', b'y', b' ', b'c', b'o',
            b'w', b' ', b'i', b's', b' ', b'v', b'e', b'r', b'y', b' ', b'o', b'l', b'd', b' ',
            b'm', b'y', /* NL */ 2, /* Print "friend you know! how about that" */
            1, 31, b'f', b'r', b'i', b'e', b'n', b'd', b' ', b'y', b'o', b'u', b' ', b'k', b'n',
            b'o', b'w', b'!', b' ', b'h', b'o', b'w', b' ', b'a', b'b', b'o', b'u', b't', b' ',
            b't', b'h', b'a', b't', /* three blank NLs */ 2, 2, 2,
            /* Print "hi mom! isn't" */
            1, 7, b'h', b'i', b' ', b'm', b'o', b'm', b'!', /* Invert(true) */
            3,    /* Print "hi mom 2!" */
            1, 9, b'h', b'i', b' ', b'm', b'o', b'm', b' ', b'2', b'!', /* Invert(false) */
            4,
        ];
        assert_eq!(bin.len(), expected_bin.len());
        assert_eq!(bin, expected_bin);
    }
}
