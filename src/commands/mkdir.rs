use std::fs;

use crate::error::{CommandError, ShellError, strerror};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::with_hint("mkdir", "missing operand", "usage: mkdir <directory>..."));
    }

    let mut errors: Vec<CommandError> = Vec::new();

    for path in args {
        if let Err(e) = fs::create_dir(&path) {
            let error = CommandError::new(
                "mkdir",
                &format!("cannot create directory '{}': {}", path, strerror(&e)),
            );
            // A missing parent is the common surprise: mkdir has no -p here.
            errors.push(match e.kind() {
                std::io::ErrorKind::NotFound => error.hint("parent directories must exist first; create them one by one"),
                _ => error,
            });
        };
    }

    if !errors.is_empty() {
        return Err(ShellError::Many(errors));
    }

    Ok(())
}