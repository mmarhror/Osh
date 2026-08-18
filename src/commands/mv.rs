use std::fs;
use std::path::Path;

use crate::commands::utils as util;
use crate::error::{ CommandError, ShellError, strerror };

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.len() < 2 {
        return Err(ShellError::one("mv", "missing file operand"));
    }

    let dest = Path::new(args.last().unwrap());
    let srcs = &args[..args.len() - 1];
    let dest_is_dir = fs
        ::metadata(dest)
        .map(|m| m.is_dir())
        .unwrap_or(false);

    if srcs.len() > 1 && !dest_is_dir {
        return Err(ShellError::one("mv", &format!("target '{}': Not a directory", dest.display())));
    }

    let mut errors = Vec::new();

    for src in srcs {
        let src_path = Path::new(src);
        let meta = match fs::symlink_metadata(src_path) {
            Ok(m) => m,
            Err(e) => {
                errors.push(
                    CommandError::new("mv", &format!("cannot stat '{}': {}", src, strerror(&e)))
                );
                continue;
            }
        };

        let dest_path = if dest_is_dir {
            match src_path.file_name() {
                Some(name) => dest.join(name),
                None => {
                    errors.push(
                        CommandError::new("mv", &format!("cannot move '{}': Invalid path", src))
                    );
                    continue;
                }
            }
        } else {
            dest.to_path_buf()
        };

        if meta.is_dir() && util::is_inside_or_same(&dest_path, src_path) {
            errors.push(
                CommandError::new(
                    "mv",
                    &format!(
                        "cannot move '{}' to a subdirectory of itself, '{}'",
                        src,
                        dest_path.display()
                    )
                )
            );
            continue;
        }

        if let Err(e) = fs::rename(src_path, &dest_path) {
            if e.kind() == std::io::ErrorKind::CrossesDevices {
                if let Err(err) = move_cross_device(src_path, &dest_path) {
                    errors.push(
                        CommandError::new(
                            "mv",
                            &format!(
                                "cannot move '{}' to '{}': {}",
                                src,
                                dest_path.display(),
                                strerror(&err)
                            )
                        )
                    );
                }
            } else {
                errors.push(
                    CommandError::new(
                        "mv",
                        &format!(
                            "cannot move '{}' to '{}': {}",
                            src,
                            dest_path.display(),
                            strerror(&e)
                        )
                    )
                );
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ShellError::Many(errors))
    }
}

fn move_cross_device(src: &Path, dest: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        let target = fs::read_link(src)?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, dest)?;
        #[cfg(not(unix))]
        fs::copy(src, dest)?;
        fs::remove_file(src)?;
    } else if meta.is_dir() {
        fs::create_dir_all(dest)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            move_cross_device(&entry.path(), &dest.join(entry.file_name()))?;
        }
        fs::remove_dir(src)?;
    } else {
        fs::copy(src, dest)?;
        fs::remove_file(src)?;
    }
    Ok(())
}
