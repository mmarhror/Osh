use std::fs;
use std::path::{ Path, PathBuf };

use crate::error::{ ShellError, strerror };

/// True if `path` is `base` itself or nested inside it.
pub fn is_inside_or_same(path: &Path, base: &Path) -> bool {
    let Ok(base_real) = fs::canonicalize(base) else {
        return false;
    };
    let mut current = path;
    loop {
        if let Ok(current_real) = fs::canonicalize(current) {
            return current_real == base_real || current_real.starts_with(&base_real);
        }
        match current.parent() {
            Some(parent) => {
                current = parent;
            }
            None => {
                return false;
            }
        }
    }
}

/// Copying/moving into a directory keeps the source's file name.
pub fn join_dest(src: &Path, dest: &Path, dest_is_dir: bool) -> PathBuf {
    match src.file_name() {
        Some(name) if dest_is_dir => dest.join(name),
        _ => dest.to_path_buf(),
    }
}

/// Resolves whether `dest` is a directory once.
pub fn check_dest_is_dir(cmd: &str, dest: &Path, src_count: usize) -> Result<bool, ShellError> {
    let dest_meta = fs::metadata(dest);
    let dest_is_dir = dest_meta.as_ref().is_ok_and(|m| m.is_dir());

    if src_count > 1 && !dest_is_dir {
        let reason = match &dest_meta {
            Ok(_) => "Not a directory".to_string(),
            Err(e) => strerror(e),
        };
        return Err(
            ShellError::with_hint(
                cmd,
                &format!("target '{}': {}", dest.display(), reason),
                "with several sources, the last argument must be an existing directory"
            )
        );
    }

    Ok(dest_is_dir)
}
