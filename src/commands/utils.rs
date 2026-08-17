use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{ShellError, strerror};

/// Parses a simple `-r`/`-R` recursive flag shared by `rm` and `cp`,
/// returning whether it was set and the remaining (non-flag) operands.
pub fn parse_recursive_flag(cmd: &str, args: &[String]) -> Result<(bool, Vec<String>), ShellError> {
    let mut recursive = false;
    let mut rest: Vec<String> = Vec::new();

    for arg in args {
        if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg.chars().skip(1) {
                match ch {
                    'r' | 'R' => recursive = true,
                    _ => {
                        return Err(ShellError::one(cmd, &format!("invalid option -- '{}'", ch)));
                    }
                }
            }
        } else {
            rest.push(arg.clone());
        }
    }

    Ok((recursive, rest))
}

/// True if `path` is `base` itself or nested inside it, resolved against
/// the nearest existing ancestor of `path` (which may not exist yet —
/// typically the not-yet-created destination of a copy/move).
pub fn is_inside_or_same(path: &Path, base: &Path) -> bool {
    let Ok(base_real) = fs::canonicalize(base) else { return false };
    let mut current = path;
    loop {
        if let Ok(current_real) = fs::canonicalize(current) {
            return current_real == base_real || current_real.starts_with(&base_real);
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => return false,
        }
    }
}

/// Copying/moving into a directory keeps the source's file name;
/// otherwise the destination is used exactly as given.
pub fn join_dest(src: &Path, dest: &Path, dest_is_dir: bool) -> PathBuf {
    match src.file_name() {
        Some(name) if dest_is_dir => dest.join(name),
        _ => dest.to_path_buf(),
    }
}

/// Resolves whether `dest` is a directory once, and — if there's more than
/// one source but `dest` isn't a directory — returns the standard
/// "target '...': Not a directory" (or stat-failure) error immediately.
pub fn check_dest_is_dir(cmd: &str, dest: &Path, src_count: usize) -> Result<bool, ShellError> {
    let dest_meta = fs::metadata(dest);
    let dest_is_dir = dest_meta.as_ref().is_ok_and(|m| m.is_dir());

    if src_count > 1 && !dest_is_dir {
        let reason = match &dest_meta {
            Ok(_) => "Not a directory".to_string(),
            Err(e) => strerror(e),
        };
        return Err(ShellError::one(cmd, &format!("target '{}': {}", dest.display(), reason)));
    }

    Ok(dest_is_dir)
}