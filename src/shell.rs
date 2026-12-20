use std::env;
use std::fs;
use std::io::{ self, Stdout, Write };
use std::mem;

use libc::{ ECHO, ICANON, STDIN_FILENO, TCSANOW };

// \x1b[2J → clear the visible screen
// \x1b[3J → clear the terminal's scrollback buffer
// \x1b[H → move cursor to top-left
const CLEAR_ALL: &str = "\x1b[2J\x1b[3J\x1b[H";

const BLUE: &str = "\x1b[38;2;97;175;239m";
const GREEN: &str = "\x1b[32m";
pub const BOLD: &str = "\x1b[1m";
pub const RESET: &str = "\x1b[0m";

const CTRL_D: u8 = 4;
const BACKSPACE: u8 = 127;

/// Turns off line buffering and echo while alive, so keys arrive one by one.
/// Restored on drop so commands like `cat` (reading stdin) get a normal terminal.
struct RawMode {
    orig: libc::termios,
}

impl RawMode {
    fn new() -> Self {
        unsafe {
            let mut orig: libc::termios = mem::zeroed();
            libc::tcgetattr(STDIN_FILENO, &mut orig);

            let mut raw = orig;
            raw.c_lflag &= !(ICANON | ECHO);

            libc::tcsetattr(STDIN_FILENO, TCSANOW, &raw);
            RawMode { orig }
        }
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(STDIN_FILENO, TCSANOW, &self.orig);
        }
    }
}

/// Clear the terminal.
pub fn reset(out: &mut Stdout) -> io::Result<()> {
    write!(out, "{CLEAR_ALL}")?;
    out.flush()
}

/// Main prompt shows the current directory ($HOME as `~`);
/// `> ` while continuing an unclosed quote or a trailing `\`.
fn display_prompt(out: &mut Stdout, continuation: bool) -> io::Result<()> {
    if continuation {
        write!(out, "> ")?;
        return out.flush();
    }

    let dir = match env::current_dir() {
        Ok(path) => {
            let path = path.to_string_lossy().to_string();
            match env::var("HOME") {
                Ok(home) if path.starts_with(&home) => format!("~{}", &path[home.len()..]),
                _ => path,
            }
        }
        Err(_) => "?".to_string(),
    };

    write!(out, "{BOLD}{BLUE}{dir}{RESET} {GREEN}➜{RESET} ")?;
    out.flush()
}

/// Reads one line with editing and tab completion.
/// Returns `None` on Ctrl+D or end of input.
pub fn read_line(out: &mut Stdout, continuation: bool) -> io::Result<Option<String>> {
    display_prompt(out, continuation)?;
    let _raw = RawMode::new();
    let mut buf = String::new();

    loop {
        let Some(ch) = read_byte() else {
            return Ok(None);
        };

        match ch {
            b'\n' | b'\r' => {
                writeln!(out)?;
                out.flush()?;
                return Ok(Some(buf));
            }
            CTRL_D => {
                return Ok(None);
            }
            b'\x1b' => consume_escape_sequence(),
            BACKSPACE => handle_backspace(&mut buf, out)?,
            b'\t' => handle_tab(&mut buf, out, continuation)?,
            _ => handle_character(ch, &mut buf, out)?,
        }
    }
}

fn read_byte() -> Option<u8> {
    let mut byte = [0u8; 1];
    let n = unsafe { libc::read(STDIN_FILENO, byte.as_mut_ptr() as *mut libc::c_void, 1) };
    if n == 1 { Some(byte[0]) } else { None }
}

/// Swallows arrow keys (`ESC [ X`) and Delete (`ESC [ 3 ~`) so they don't print garbage.
fn consume_escape_sequence() {
    if read_byte() != Some(b'[') {
        return;
    }
    if read_byte() == Some(b'3') {
        read_byte();
    }
}

fn handle_backspace(buf: &mut String, out: &mut Stdout) -> io::Result<()> {
    if buf.pop().is_none() {
        return Ok(());
    }
    // \x08 moves the cursor back, \x1b[K clears everything after it
    write!(out, "\x08\x1b[K")?;
    out.flush()
}

fn handle_character(ch: u8, buf: &mut String, out: &mut Stdout) -> io::Result<()> {
    if !(32..127).contains(&ch) {
        return Ok(());
    }
    let c = ch as char;
    buf.push(c);
    write!(out, "{c}")?;
    out.flush()
}

/// Completes file names for arguments (not the command itself).
fn handle_tab(buf: &mut String, out: &mut Stdout, continuation: bool) -> io::Result<()> {
    if !buf.contains(' ') {
        return Ok(());
    }

    let last_word = if buf.ends_with(' ') { "" } else { buf.split_whitespace().last().unwrap_or("") };
    let matches = find_matches(last_word);

    match matches.as_slice() {
        [] => Ok(()),
        [only] => {
            let suffix = only[last_word.len()..].to_string();
            buf.push_str(&suffix);
            write!(out, "{suffix}")?;
            out.flush()
        }
        many => {
            writeln!(out)?;
            for name in many {
                writeln!(out, "  {name}")?;
            }
            display_prompt(out, continuation)?;
            write!(out, "{buf}")?;
            out.flush()
        }
    }
}

/// Entries whose name starts with the typed prefix; directories get a trailing `/`.
fn find_matches(prefix: &str) -> Vec<String> {
    let (dir, file) = match prefix.rfind('/') {
        Some(idx) => (&prefix[..=idx], &prefix[idx + 1..]),
        None => ("", prefix),
    };

    let Ok(entries) = fs::read_dir(if dir.is_empty() { "." } else { dir }) else {
        return vec![];
    };

    let mut matches: Vec<String> = entries
        .flatten()
        // keep names starting with the prefix
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(file))
        // rebuild the full path, marking directories
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let slash = if entry.path().is_dir() { "/" } else { "" };
            format!("{dir}{name}{slash}")
        })
        .collect();
    matches.sort();
    matches
}
