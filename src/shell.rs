use std::io::{ self, Stdout, Write };

const CLEAR_ALL: &str = "\x1b[2J\x1b[3J\x1b[H";

pub const BOLD: &str = "\x1b[1m";
pub const RESET: &str = "\x1b[0m";

/// Clear the terminal.
pub fn reset(out: &mut Stdout) -> Result<(), io::Error> {
    print!("{CLEAR_ALL}");
    out.flush()
}
