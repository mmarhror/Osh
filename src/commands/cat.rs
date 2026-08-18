use std::fs;
use std::io::{ self, BufRead, Write };

use crate::error::{ CommandError, ShellError };

pub fn run(mut args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        args.push("-".to_string());
    }

    let mut out = io::stdout();
    let mut errors: Vec<CommandError> = Vec::new();

    for path in args {
        if path == "-" {
            let stdin = io::stdin();
            let mut handle = stdin.lock();
            let mut buffer = Vec::new();

            loop {
                buffer.clear();
                match handle.read_until(b'\n', &mut buffer) {
                    Ok(0) => {
                        break;
                    } // EOF (Ctrl+D)
                    Ok(_) => {
                        if let Err(e) = out.write_all(&buffer).and_then(|_| out.flush()) {
                            errors.push(CommandError::new_io("cat", "-", &e));
                            break;
                        }
                    }
                    Err(e) => {
                        errors.push(CommandError::new_io("cat", "-", &e));
                        break;
                    }
                }
            }
        } else {
            match fs::read(&path) {
                Ok(content) => {
                    if let Err(e) = out.write_all(&content).and_then(|_| out.flush()) {
                        errors.push(CommandError::new_io("cat", &path, &e));
                    }
                }
                Err(e) => {
                    errors.push(CommandError::new_io("cat", &path, &e));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(ShellError::Many(errors));
    }

    Ok(())
}
