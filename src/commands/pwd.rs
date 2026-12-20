use std::env;

use crate::error::{ ShellError, strerror };

pub fn run() -> Result<(), ShellError> {
    let cwd = env::current_dir().map_err(|e| ShellError::one("pwd", &strerror(&e)))?;

    println!("{}", cwd.display());

    Ok(())
}
