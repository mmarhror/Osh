use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::commands::utils as util;
use crate::error::{ CommandError, ShellError, strerror };

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::one("cp", "missing file operand"));
    }
    if args.len() < 2 {
        return Err(
            ShellError::one("cp", &format!("missing destination file operand after '{}'", args[0]))
        );
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];
    let dest_is_dir = util::check_dest_is_dir("cp", dest, srcs.len())?;

    let mut errors: Vec<CommandError> = Vec::new();
    for src in srcs {
        copy_path(src, dest, dest_is_dir, &mut errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ShellError::Many(errors))
    }
}

/// Copies a single top-level operand. Pushes into a shared `errors` list.
fn copy_path(src: &str, dest: &Path, dest_is_dir: bool, errors: &mut Vec<CommandError>) {
    let src_path = Path::new(src);
    let Some(meta) = track(errors, "cannot stat", src_path, fs::metadata(src_path)) else {
        return;
    };

    if meta.is_dir() {
        errors.push(
            CommandError::new("cp", &format!("-r not specified; omitting directory '{}'", src))
        );
        return;
    }

    let dest_path = util::join_dest(src_path, dest, dest_is_dir);

    if let Ok(dest_meta) = fs::metadata(&dest_path) {
        if dest_meta.dev() == meta.dev() && dest_meta.ino() == meta.ino() {
            errors.push(
                CommandError::new(
                    "cp",
                    &format!("'{}' and '{}' are the same file", src, dest_path.display())
                )
            );
            return;
        }
    }

    track(errors, "cannot create regular file", &dest_path, fs::copy(src_path, &dest_path));
}

/// Runs a fallible filesystem operation; on failure, pushes a
/// "<verb> '<path>': <reason>" error and returns `None`.
fn track<T>(
    errors: &mut Vec<CommandError>,
    verb: &str,
    path: &Path,
    result: io::Result<T>
) -> Option<T> {
    match result {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(
                CommandError::new("cp", &format!("{} '{}': {}", verb, path.display(), strerror(&e)))
            );
            None
        }
    }
}
