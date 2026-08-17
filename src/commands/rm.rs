use std::fs;
use std::path::Path;

use crate::commands::utils as util;
use crate::error::{CommandError, ShellError, strerror};

fn ends_in_dot_or_dotdot(path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    let last_component = trimmed.rsplit('/').next().unwrap_or(trimmed);
    last_component == "." || last_component == ".."
}

/// Removes a single top-level operand. Pushes into a shared `errors` list
/// because `-r` on a directory can now surface more than one failure.
fn remove_path(path: &str, recursive: bool, errors: &mut Vec<CommandError>) {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => {
            errors.push(CommandError::new(
                "rm",
                &format!("cannot remove '{}': {}", path, strerror(&e)),
            ));
            return;
        }
    };

    if meta.file_type().is_dir() {
        if !recursive {
            errors.push(CommandError::new(
                "rm",
                &format!("cannot remove '{}': Is a directory", path),
            ));
            return;
        }
        if ends_in_dot_or_dotdot(path) {
            errors.push(CommandError::new(
                "rm",
                &format!(
                    "refusing to remove '.' or '..' directory: skipping '{}'",
                    path
                ),
            ));
            return;
        }
        remove_dir_recursive(Path::new(path), errors);
    } else if let Err(e) = fs::remove_file(path) {
        errors.push(CommandError::new(
            "rm",
            &format!("cannot remove '{}': {}", path, strerror(&e)),
        ));
    }
}

/// Recursively removes a directory tree, continuing past individual
/// failures (e.g. a permission-locked file) instead of stopping at the
/// first one — matching GNU rm, which clears everything it can and
/// reports each failure it hits. Returns true if `path` and everything
/// inside it was fully removed; a false-returning child suppresses the
/// parent's own rmdir (and its "Directory not empty" noise), since the
/// real cause was already reported deeper down.
fn remove_dir_recursive(path: &Path, errors: &mut Vec<CommandError>) -> bool {
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(e) => {
            errors.push(CommandError::new(
                "rm",
                &format!("cannot remove '{}': {}", path.display(), strerror(&e)),
            ));
            return false;
        }
    };

    let mut fully_cleared = true;

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push(CommandError::new(
                    "rm",
                    &format!("cannot remove '{}': {}", path.display(), strerror(&e)),
                ));
                fully_cleared = false;
                continue;
            }
        };

        let entry_path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);

        if is_dir {
            fully_cleared &= remove_dir_recursive(&entry_path, errors);
        } else if let Err(e) = fs::remove_file(&entry_path) {
            errors.push(CommandError::new(
                "rm",
                &format!("cannot remove '{}': {}", entry_path.display(), strerror(&e)),
            ));
            fully_cleared = false;
        }
    }

    if fully_cleared {
        if let Err(e) = fs::remove_dir(path) {
            errors.push(CommandError::new(
                "rm",
                &format!("cannot remove '{}': {}", path.display(), strerror(&e)),
            ));
            fully_cleared = false;
        }
    }

    fully_cleared
}

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let (recursive, paths) = util::parse_recursive_flag("rm", &args)?;

    if paths.is_empty() {
        return Err(ShellError::one("rm", "missing operand"));
    }

    let mut errors: Vec<CommandError> = Vec::new();
    for path in &paths {
        remove_path(path, recursive, &mut errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ShellError::Many(errors))
    }
}