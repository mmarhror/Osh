use std::fmt;
use std::io;

#[derive(Debug)]
pub struct CommandError {
    cmd: String,
    msg: String,
}

impl CommandError {
    pub fn new(cmd: &str, msg: &str) -> Self {
        CommandError {
            cmd: cmd.to_string(),
            msg: msg.to_string(),
        }
    }

    pub fn new_io(cmd: &str, path: &str, e: &io::Error) -> Self {
        CommandError::new(cmd, &format!("{}: {}", path, strerror(e)))
    }
}

pub fn strerror(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound => "No such file or directory".to_string(),
        io::ErrorKind::PermissionDenied => "Permission denied".to_string(),
        io::ErrorKind::AlreadyExists => "File exists".to_string(),
        io::ErrorKind::IsADirectory => "Is a directory".to_string(),
        _ => e.to_string(),
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.cmd.is_empty() {
            write!(f, "{}", self.msg)
        } else {
            write!(f, "{}: {}", self.cmd, self.msg)
        }
    }
}

#[warn(dead_code)]
#[derive(Debug)]
pub enum ShellError {
    One(CommandError),
    Many(Vec<CommandError>),
    UnclosedQuote, 
}

impl ShellError {
    pub fn one(cmd: &str, msg: &str) -> Self {
        ShellError::One(CommandError::new(cmd, msg))
    }

    // pub fn one_io(cmd: &str, path: &str, e: &io::Error) -> Self {
    //     ShellError::One(CommandError::new_io(cmd, path, e))
    // }
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShellError::One(e) => write!(f, "{}", e),
            ShellError::Many(errs) => {
                for e in errs {
                    writeln!(f, "{}", e)?;
                }
                Ok(())
            }
            ShellError::UnclosedQuote => write!(f, "osh: Syntax error: unclosed quote"),
        }
    }
}