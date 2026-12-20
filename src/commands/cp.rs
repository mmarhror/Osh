use std::fs;
use std::path::Path;

use crate::commands::utils as util;
use crate::error::{ CommandError, ShellError, strerror };

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::with_hint("cp", "missing file operand", "usage: cp <source>... <destination>"));
    }
    if args.len() < 2 {
        return Err(
            ShellError::with_hint(
                "cp",
                &format!("missing destination after '{}'", args[0]),
                "usage: cp <source>... <destination>"
            )
        );
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];
    let dest_is_dir = util::check_dest_is_dir("cp", dest, srcs.len())?;

    let mut errors: Vec<CommandError> = Vec::new();
    for src in srcs {
        let src_path = Path::new(src);
        let dest_path = util::join_dest(src_path, dest, dest_is_dir);

        if let (Ok(src_meta), Ok(dest_meta)) = (fs::metadata(src_path), fs::metadata(&dest_path)) {
            use std::os::unix::fs::MetadataExt;
            if src_meta.dev() == dest_meta.dev() && src_meta.ino() == dest_meta.ino() {
                errors.push(
                    CommandError::new(
                        "cp",
                        &format!("'{}' and '{}' are the same file", src, dest_path.display())
                    )
                );
                continue;
            }
        }

        if let Ok(meta) = fs::metadata(src_path) {
            if meta.is_dir() {
                errors.push(
                    CommandError::new("cp", &format!("omitting directory '{}'", src))
                        .hint("cp copies files only; use 'mv' to move a directory")
                );
                continue;
            }
        }

        if let Err(e) = fs::copy(src_path, &dest_path) {
            errors.push(
                CommandError::new(
                    "cp",
                    &format!(
                        "cannot create regular file '{}': {}",
                        dest_path.display(),
                        strerror(&e)
                    )
                )
            );
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ShellError::Many(errors))
    }
}
