use std::fs;
use std::path::Path;

use crate::error::{CommandError, ShellError};

/// Parses `rm` arguments, extracting the `-r` flag and the list of target paths.
/// Everything after a bare `--` is treated as a path, even if it starts with `-`.
fn parse_args(args: &[String]) -> Result<(bool, Vec<String>), ShellError> {
    let mut recursive = false;
    let mut paths: Vec<String> = Vec::new();
    let mut end_of_flags = false;

    for arg in args {
        if !end_of_flags && arg == "--" {
            end_of_flags = true;
            continue;
        }

        if !end_of_flags && is_flag(arg) {
            // Iterate by char, not by byte index, so a multi-byte
            // character right after '-' can never cause a panic.
            for ch in arg.chars().skip(1) {
                match ch {
                    'r' => recursive = true,
                    _ => {
                        return Err(ShellError::one(
                            "rm",
                            &format!("invalid option -- '{}'", ch),
                        ));
                    }
                }
            }
        } else {
            paths.push(arg.clone());
        }
    }

    Ok((recursive, paths))
}

/// Returns true if the argument looks like a flag (e.g. "-r"), not a bare "-".
fn is_flag(arg: &str) -> bool {
    arg.starts_with('-') && arg.len() > 1
}

/// Returns true if the path's final component is "." or "..",
/// e.g. ".", "..", "./", "../", "foo/..", "foo/.".
/// Real `rm` refuses to remove these for safety, regardless of nesting.
fn ends_in_dot_or_dotdot(path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    let last_component = trimmed.rsplit('/').next().unwrap_or(trimmed);
    last_component.is_empty() || last_component == "." || last_component == ".."
}

/// Returns true if `path` resolves to the filesystem root "/".
/// Mirrors GNU rm's `--preserve-root` default: refuse to recursively
/// wipe out "/" (e.g. via "/", "/..", or a symlink chain that resolves to it).
fn is_root_path(path: &str) -> bool {
    Path::new(path)
        .canonicalize()
        .map(|canonical| canonical == Path::new("/"))
        .unwrap_or(false)
}

/// Removes a single path, dispatching to file or directory removal.
fn remove_path(path: &str, recursive: bool) -> Result<(), CommandError> {
    if recursive && ends_in_dot_or_dotdot(path) {
        return Err(CommandError::new(
            "rm",
            &format!("refusing to remove '.' or '..' directory: skipping '{}'", path),
        ));
    }

    // Use symlink_metadata (lstat), NOT exists()/is_dir(), so we never
    // silently follow a symlink to decide what we're removing. This means:
    //   - a symlink pointing at a directory is treated as a symlink (unlinked),
    //     never recursed into
    //   - a dangling symlink is still detected and removable, instead of
    //     wrongly reporting "No such file or directory"
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => {
            return Err(CommandError::new(
                "rm",
                &format!("cannot remove '{}': No such file or directory", path),
            ));
        }
    };

    if meta.file_type().is_dir() {
        if recursive {
            if is_root_path(path) {
                return Err(CommandError::new(
                    "rm",
                    &format!("refusing to remove '{}': is the root directory", path),
                ));
            }
            fs::remove_dir_all(path).map_err(|e| CommandError::new_io("rm", path, &e))
        } else {
            Err(CommandError::new(
                "rm",
                &format!("cannot remove '{}': Is a directory", path),
            ))
        }
    } else {
        // Regular file OR symlink (including dangling ones). remove_file
        // unlinks the symlink itself — it never touches whatever it points to.
        fs::remove_file(path).map_err(|e| CommandError::new_io("rm", path, &e))
    }
}

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let (recursive, paths) = parse_args(&args)?;

    if paths.is_empty() {
        return Err(ShellError::one("rm", "missing operand"));
    }

    let errors: Vec<CommandError> = paths
        .iter()
        .filter_map(|path| remove_path(path, recursive).err())
        .collect();

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ShellError::Many(errors))
    }
}