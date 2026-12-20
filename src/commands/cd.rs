use std::env;
use std::fs;
use std::path::PathBuf;

use crate::error::{ ShellError, strerror };

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let target = match args.len() {
        0 => home_dir()?,
        1 => resolve_arg(&args[0])?,
        _ => {
            return Err(ShellError::with_hint("cd", "too many arguments", "usage: cd [directory]"));
        }
    };

    // Built manually to match bash's own builtin format exactly:
    // "cd: <path>: <reason>" — no quotes, no "cannot cd to" verb, unlike
    // the coreutils-style ("cmd: cannot X 'path': reason") other commands use.
    let resolved = fs
        ::canonicalize(&target)
        .map_err(|e| ShellError::one("cd", &format!("{}: {}", target.display(), strerror(&e))))?;

    if !resolved.is_dir() {
        return Err(ShellError::one("cd", &format!("{}: Not a directory", resolved.display())));
    }

    env::set_current_dir(&resolved).map_err(|e|
        ShellError::one("cd", &format!("{}: {}", resolved.display(), strerror(&e)))
    )
}

fn home_dir() -> Result<PathBuf, ShellError> {
    env::var("HOME")
        .map(PathBuf::from)
        .map_err(|_| ShellError::one("cd", "HOME not set"))
}

fn resolve_arg(arg: &str) -> Result<PathBuf, ShellError> {
    if arg == "~" || arg == "-" {
        return home_dir();
    }
    if let Some(rest) = arg.strip_prefix("~/") {
        return Ok(home_dir()?.join(rest));
    }
    Ok(PathBuf::from(arg))
}
