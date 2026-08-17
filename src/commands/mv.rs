use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::commands::utils as util;
use crate::error::{CommandError, ShellError, strerror};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::one("mv", "missing file operand"));
    }
    if args.len() < 2 {
        return Err(ShellError::one(
            "mv",
            &format!("missing destination file operand after '{}'", args[0]),
        ));
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];
    let dest_is_dir = util::check_dest_is_dir("mv", dest, srcs.len())?;

    let mut errors: Vec<CommandError> = Vec::new();
    for src in srcs {
        if let Err(e) = move_path(src, dest, dest_is_dir) {
            errors.push(e);
        }
    }

    if !errors.is_empty() {
        return Err(ShellError::Many(errors));
    }

    Ok(())
}

fn move_path(src: &str, dest: &Path, dest_is_dir: bool) -> Result<(), CommandError> {
    let src_path = Path::new(src);

    let meta = fs::symlink_metadata(src_path).map_err(|e| {
        CommandError::new("mv", &format!("cannot stat '{}': {}", src, strerror(&e)))
    })?;

    let dest_path = util::join_dest(src_path, dest, dest_is_dir);

    if let Ok(dest_meta) = fs::symlink_metadata(&dest_path) {
        if dest_meta.dev() == meta.dev() && dest_meta.ino() == meta.ino() {
            return Err(CommandError::new(
                "mv",
                &format!("'{}' and '{}' are the same file", src, dest_path.display()),
            ));
        }
    }

    // A directory can't be moved into its own subtree. rename() below
    // would fail on this too, but only with a raw "Invalid argument" —
    // this check gives real mv's specific wording instead.
    if meta.is_dir() && util::is_inside_or_same(&dest_path, src_path) {
        return Err(CommandError::new(
            "mv",
            &format!(
                "cannot move '{}' to a subdirectory of itself, '{}'",
                src,
                dest_path.display()
            ),
        ));
    }

    let failed = |e: &io::Error| {
        CommandError::new(
            "mv",
            &format!(
                "cannot move '{}' to '{}': {}",
                src,
                dest_path.display(),
                strerror(e)
            ),
        )
    };

    match fs::rename(src_path, &dest_path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices && meta.is_file() => {
            fs::copy(src_path, &dest_path).map_err(|e| failed(&e))?;
            fs::remove_file(src_path).map_err(|e| failed(&e))
        }
        Err(e) => Err(failed(&e)),
    }
}