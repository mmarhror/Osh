mod shell;
mod parser;
mod commands;
mod error;

use std::io;

fn main() {
    let mut stdout = io::stdout();

    // Install the SIGINT handler so Ctrl+C doesn't kill the shell.
    // shell::install_signal_handler();

    if let Err(e) = shell::reset(&mut stdout) {
        eprintln!("{}", error::ShellError::one("osh", &format!("cannot reset terminal: {}", error::strerror(&e))));
        return;
    }

    let mut buf = String::new();

    loop {
        // ── Prompt + Read ──────────────────────────────────────
        let line = match shell::read_line(&mut stdout, !buf.is_empty()) {
            Ok(Some(line)) => line,
            Ok(None) | Err(_) => {
                println!();
                break;
            }
        };
        // Keep the newline so the parser sees line continuations.
        buf.push_str(&line);
        buf.push('\n');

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
