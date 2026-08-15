use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CommandError, ShellError};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::one("cp", "Missing operand"));
    }

    if args.len() < 2 {
        return Err(ShellError::one("cp", "Missing destination"));
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];

    // Stat the destination exactly once, up front — avoids a redundant
    // syscall per source and a TOCTOU window between the two checks.
    let dest_is_dir = dest.is_dir();

    if srcs.len() > 1 && !dest_is_dir {
        return Err(ShellError::one("cp", &format!("{}: Not a directory", dest.display())));
    }

    let mut errors: Vec<CommandError> = Vec::new();
    for src in srcs {
        if let Err(e) = copy_file(src, dest, dest_is_dir) {
            errors.push(e);
        }
    }

    if !errors.is_empty() {
        return Err(ShellError::Many(errors));
    }

    Ok(())
}

fn copy_file(src: &str, dest: &Path, dest_is_dir: bool) -> Result<(), CommandError> {
    let src_path = Path::new(src);

    // symlink_metadata would tell us about a symlink itself rather than its
    // target, but plain cp (no -P) follows symlinks by default, so we use
    // regular metadata here — this also gives one clear "does src exist"
    // check instead of letting fs::copy fail later with a vague OS error.
    let src_meta = fs::metadata(src_path).map_err(|_| {
        CommandError::new("cp", &format!("cannot stat '{}': No such file or directory", src))
    })?;

    // Without -r, cp refuses to copy directories — matches GNU cp's message.
    if src_meta.is_dir() {
        return Err(CommandError::new(
            "cp",
            &format!("-r not specified; omitting directory '{}'", src),
        ));
    }

    let dest_path = get_dest_path(src_path, dest, dest_is_dir)?;

    check_same_file(src, src_path, &dest_path)?;

    fs::copy(src_path, &dest_path).map_err(|e| CommandError::new_io("cp", &src, &e))?;

    Ok(())
}

fn get_dest_path(src: &Path, dest: &Path, dest_is_dir: bool) -> Result<PathBuf, CommandError> {
    if dest_is_dir {
        let filename = src
            .file_name()
            .ok_or_else(|| CommandError::new("cp", &format!("{}: Invalid filename", src.display())))?;

        Ok(dest.join(filename))
    } else {
        Ok(dest.to_path_buf())
    }
}

fn check_same_file(src: &str, src_path: &Path, dest_path: &Path) -> Result<(), CommandError> {
    if let Ok(src_real) = fs::canonicalize(src_path) {
        if let Ok(dest_real) = fs::canonicalize(dest_path) {
            if src_real == dest_real {
                return Err(CommandError::new(
                    "cp",
                    &format!("'{}' and '{}' are the same file", src, dest_path.display()),
                ));
            }
        }
    }
    Ok(())
}