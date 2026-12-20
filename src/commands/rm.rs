use std::fs;
use std::path::Path;

use crate::error::{CommandError, ShellError, strerror};

fn is_dot_or_dotdot(path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    let base = trimmed.rsplit('/').next().unwrap_or(trimmed);
    base == "." || base == ".."
}

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let mut recursive = false;
    let mut paths = Vec::new();

    for arg in &args {
        let Some(flags) = arg.strip_prefix('-').filter(|flags| !flags.is_empty()) else {
            paths.push(arg.clone());
            continue;
        };
        // Grouped flags like `-rR`; anything else is rejected instead of treated as a path.
        for flag in flags.chars() {
            match flag {
                'r' | 'R' => recursive = true,
                _ => return Err(ShellError::with_hint("rm", &format!("invalid option '-{}'", flag), "usage: rm [-r] <path>...")),
            }
        }
    }

    if paths.is_empty() {
        return Err(ShellError::with_hint("rm", "missing operand", "usage: rm [-r] <path>..."));
    }

    let mut errors: Vec<CommandError> = Vec::new();

    for path in paths {
        let p = Path::new(&path);
        let meta = match fs::symlink_metadata(p) {
            Ok(m) => m,
            Err(e) => {
                errors.push(CommandError::new("rm", &format!("cannot remove '{}': {}", path, strerror(&e))));
                continue;
            }
        };

        if meta.is_dir() {
            if !recursive {
                errors.push(CommandError::new("rm", &format!("cannot remove '{}': Is a directory", path))
                    .hint(&format!("use 'rm -r {}' to remove it and everything inside", path)));
                continue;
            }
            
            if is_dot_or_dotdot(&path) {
                errors.push(CommandError::new("rm", &format!("refusing to remove '.' or '..' directory: skipping '{}'", path)));
                continue;
            }

            if let Err(e) = fs::remove_dir_all(p) {
                errors.push(CommandError::new("rm", &format!("cannot remove '{}': {}", path, strerror(&e))));
            }
        } else {
            if let Err(e) = fs::remove_file(p) {
                errors.push(CommandError::new("rm", &format!("cannot remove '{}': {}", path, strerror(&e))));
            }
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(ShellError::Many(errors)) }
}