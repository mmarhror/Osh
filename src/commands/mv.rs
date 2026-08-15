use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CommandError, ShellError};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::one("mv", "Missing operand"));
    }

    if args.len() < 2 {
        return Err(ShellError::one("mv", "Missing destination"));
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];

    // Stat the destination exactly once, up front. Re-checking it inside the
    // loop (as before) means an extra syscall per source AND a TOCTOU window
    // where the destination's type could change mid-loop.
    let dest_is_dir = dest.is_dir();

    if srcs.len() > 1 && !dest_is_dir {
        return Err(ShellError::one("mv", &format!("{}: Not a directory", dest.display())));
    }

    let mut errors: Vec<CommandError> = Vec::new();

    for src in srcs {
        if let Err(e) = move_one(src, dest, dest_is_dir) {
            errors.push(e);
        }
    }

    if !errors.is_empty() {
        return Err(ShellError::Many(errors));
    }

    Ok(())
}

/// Moves a single source to/into the destination, with the safety checks
/// real `mv` applies: the source must exist, source and destination must
/// not be the same file, and a directory can't be moved into itself or
/// one of its own subdirectories.
fn move_one(src: &String, dest: &Path, dest_is_dir: bool) -> Result<(), CommandError> {
    let src_path = Path::new(src);

    // symlink_metadata (lstat) instead of exists(): tells us about the
    // source itself (not whatever a symlink points at) and gives one
    // clear error up front instead of a vague failure from rename() later.
    let src_meta = fs::symlink_metadata(src_path).map_err(|_| {
        CommandError::new("mv", &format!("cannot stat '{}': No such file or directory", src))
    })?;

    let dest_path = get_dest_path(src_path, dest, dest_is_dir)?;

    // `mv foo foo`, `mv foo ./foo`, or dest being a symlink back to src:
    // catch all of these by resolving both paths and comparing.
    if paths_are_same_file(src_path, &dest_path) {
        return Err(CommandError::new(
            "mv",
            &format!("'{}' and '{}' are the same file", src, dest_path.display()),
        ));
    }

    // `mv foo foo/bar`: moving a directory into itself or a descendant of
    // itself. The OS usually rejects this, but with a cryptic errno —
    // catching it ourselves gives a clear, GNU-mv-style message.
    if src_meta.is_dir() && is_subpath_of(&dest_path, src_path) {
        return Err(CommandError::new(
            "mv",
            &format!(
                "cannot move '{}' to a subdirectory of itself, '{}'",
                src,
                dest_path.display()
            ),
        ));
    }

    fs::rename(src_path, &dest_path).map_err(|e| CommandError::new_io("mv", src, &e))
}

/// Resolves the actual destination path for one source: inside `dest` under
/// its own file name if `dest` is a directory, otherwise `dest` verbatim.
fn get_dest_path(src: &Path, dest: &Path, dest_is_dir: bool) -> Result<PathBuf, CommandError> {
    if dest_is_dir {
        let filename = src
            .file_name()
            .ok_or_else(|| CommandError::new("mv", &format!("{}: Invalid filename", src.display())))?;

        Ok(dest.join(filename))
    } else {
        Ok(dest.to_path_buf())
    }
}

/// Best-effort "is this the same file on disk" check. Falls back to `false`
/// if either side can't be resolved (e.g. a destination that doesn't exist
/// yet) — a nonexistent path can never be "the same file" as the source.
fn paths_are_same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Returns true if `path` is `base` itself or nested inside it, after
/// resolving both. Used to catch "moving a directory into its own tree".
/// `path` may not exist yet (e.g. a not-yet-created destination file), so
/// we walk up to its nearest existing ancestor before canonicalizing.
fn is_subpath_of(path: &Path, base: &Path) -> bool {
    let base = match base.canonicalize() {
        Ok(b) => b,
        Err(_) => return false,
    };

    let mut current = path;
    loop {
        if let Ok(canonical) = current.canonicalize() {
            return canonical.starts_with(&base);
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => return false,
        }
    }
}