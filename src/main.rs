mod shell;
mod parser;
mod commands;
mod error;

use std::io::{ self, Write };
use shell::{ BOLD, RESET };

const RED: &str = "\x1b[38;2;224;108;117m";

fn display_error(msg: &str) {
    eprintln!("{BOLD}{RED}ERROR{RESET}: {msg}")
}

fn main() {
    let mut stdout = io::stdout();

    // Install the SIGINT handler so Ctrl+C doesn't kill the shell.
    shell::install_signal_handler();

    if let Err(e) = shell::reset(&mut stdout) {
        display_error(&format!("Failed to reset terminal: {}", e));
        return;
    }

    let mut buf = String::new();

    loop {
        // ── Prompt ─────────────────────────────────────────────
        if buf.is_empty() {
            print!("$ ");
        } else {
            print!("> ");
        }

        if stdout.flush().is_err() {
            break;
        }

        // ── Read ───────────────────────────────────────────────
        let bytes = match io::stdin().read_line(&mut buf) {
            Ok(n) => n,
            Err(_) => {
                println!();
                break;
            }
        };

        if shell::take_sigint() {
            println!();
            buf.clear();
            continue;
        }

        if bytes == 0 {
            println!();
            break;
        }

        // ── Parse ──────────────────────────────────────────────
        let (cmd, args) = match parser::parse(&buf) {
            Ok(Some(parsed)) => {
                buf.clear();
                parsed
            }
            Ok(None) => {
                buf.clear();
                continue;
            }
            Err(error::ShellError::UnclosedQuote) => {
                continue;
            }
            Err(e) => {
                eprintln!("{}", e);
                buf.clear();
                continue;
            }
        };

        // ── Built-in: exit ─────────────────────────────────────
        if cmd == "exit" {
            break;
        }

        // ── Dispatch ───────────────────────────────────────────
        if let Err(e) = commands::exec(&cmd, args) {
            eprintln!("{}", e);
        }
    }
}
