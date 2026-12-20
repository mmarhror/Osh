use std::fmt;
use std::io;

use crate::shell::{ BOLD, RESET };

const RED: &str = "\x1b[38;2;224;108;117m";
const DIM: &str = "\x1b[2m";

#[derive(Debug)]
pub struct CommandError {
    cmd: String,
    msg: String,
    hint: Option<String>,
}

impl CommandError {
    pub fn new(cmd: &str, msg: &str) -> Self {
        CommandError {
            cmd: cmd.to_string(),
            msg: msg.to_string(),
            hint: None,
        }
    }

    pub fn new_io(cmd: &str, path: &str, e: &io::Error) -> Self {
        CommandError::new(cmd, &format!("{}: {}", path, strerror(e)))
    }

    /// Adds a second line telling the user what to do next.
    pub fn hint(mut self, hint: &str) -> Self {
        self.hint = Some(hint.to_string());
        self
    }
}

pub fn strerror(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound => "No such file or directory".to_string(),
        io::ErrorKind::PermissionDenied => "Permission denied".to_string(),
        io::ErrorKind::AlreadyExists => "File exists".to_string(),
        io::ErrorKind::IsADirectory => "Is a directory".to_string(),
        io::ErrorKind::NotADirectory => "Not a directory".to_string(),
        io::ErrorKind::DirectoryNotEmpty => "Directory not empty".to_string(),
        io::ErrorKind::ReadOnlyFilesystem => "Read-only file system".to_string(),
        // Drop the " (os error N)" suffix Rust appends; it means nothing to the user.
        _ => {
            let text = e.to_string();
            match text.find(" (os error") {
                Some(idx) => text[..idx].to_string(),
                None => text,
            }
        }
    }
}

/// Colors only when stderr is a terminal, so redirected output stays plain.
fn stderr_is_tty() -> bool {
    unsafe { libc::isatty(libc::STDERR_FILENO) == 1 }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (red, bold, dim, reset) = if stderr_is_tty() {
            (RED, BOLD, DIM, RESET)
        } else {
            ("", "", "", "")
        };

        write!(f, "{bold}{red}✗{reset} {bold}{}{reset}: {}", self.cmd, self.msg)?;
        if let Some(hint) = &self.hint {
            write!(f, "\n  {dim}hint: {hint}{reset}")?;
        }
        Ok(())
    }
}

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

    /// Single error with a hint line, e.g. the command's usage.
    pub fn with_hint(cmd: &str, msg: &str, hint: &str) -> Self {
        ShellError::One(CommandError::new(cmd, msg).hint(hint))
    }
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShellError::One(e) => write!(f, "{}", e),
            ShellError::Many(errs) => {
                let lines: Vec<String> = errs
                    .iter()
                    .map(|e| e.to_string())
                    .collect();
                write!(f, "{}", lines.join("\n"))
            }
            ShellError::UnclosedQuote => write!(f, "{}", CommandError::new("osh", "unclosed quote")),
        }
    }
}
