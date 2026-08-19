# 0-Shell

A minimalist Unix-like shell written in Rust. It uses only the Rust standard
library and `libc` for native system calls — it never spawns external
binaries or a system shell (no `std::process::Command`, no `bash`/`sh`
subprocesses). Every built-in command is a native Rust implementation that
operates directly on the filesystem via `std::fs` / `std::env`.

## Supported Commands

| Command | Description |
|---|---|
| `echo [args...]` | Prints its arguments to stdout, joined by spaces. Double quotes preserve internal whitespace. |
| `cd [dir]` | Changes the working directory. With no argument, changes to `$HOME`. |
| `pwd` | Prints the current working directory. |
| `ls [-l] [-a] [-F] [paths...]` | Lists directory contents. `-l` for long format (permissions, owner, group, size, modified time), `-a` to include hidden entries (`.`/`..`/dotfiles), `-F` to append a type indicator (`/`, `@`, `*`, `|`, `=`). Flags can be combined, e.g. `-la`. |
| `cat [files...]` | Prints the contents of one or more files. |
| `cp <src> <dest>` / `cp <src...> <dest-dir>` | Copies one or more **files**. Directories are not currently supported — passing a directory as a source is skipped with a warning message rather than copied. |
| `mv <src...> <dest>` | Moves or renames files and directories, including across filesystems/devices. |
| `rm [-r\|-R] <paths...>` | Removes files. Use `-r` or `-R` to remove directories recursively. |
| `mkdir <dirs...>` | Creates one or more directories (non-recursive — parent directories must already exist). |
| `exit` | Terminates the shell. |

No other flags or commands are implemented. In particular: `cp` has **no**
recursive/`-r` mode, `ls` has no flags beyond `-l`/`-a`/`-F`, and `mkdir` has
no `-p`.

## Execution Flow & Architecture

1. **Prompt** — The shell prints `$ ` (or `> ` if a previous line ended in
   the middle of an unclosed quote, signaling a continuation) and flushes
   stdout.
2. **Read** — A line is read from stdin. If stdin is closed (Ctrl+D / EOF),
   the shell prints a trailing newline and exits cleanly with status 0.
3. **Parse** — The raw line is tokenized by a hand-written, quote-aware
   parser (`src/parser.rs`). It supports double quotes, single quotes
   (no escape processing inside them), backslash escaping, and
   backslash-newline line continuation. If a quote is left unclosed, the
   parser signals this and the shell loops back to read another line
   instead of executing anything, appending to the same buffer.
4. **Dispatch** — The first token is the command name, the rest are
   arguments. `exit` is handled directly in the main loop; every other
   command is looked up in `src/commands/mod.rs`, which matches the name
   against a fixed set of built-ins and calls the corresponding module
   (`echo`, `cd`, `pwd`, `ls`, `cat`, `cp`, `mv`, `rm`, `mkdir`). An
   unrecognized name produces `Command '<name>' not found`.
5. **Execute** — Each command module performs its work natively using
   `std::fs`/`std::env` (and `libc` where needed, e.g. `ls -l` resolving
   UID/GID to user/group names). No subprocess is ever spawned.
6. **Error handling** — Commands return a `Result`; failures are collected
   into a shared error type (`src/error.rs`) and printed to stderr without
   crashing the shell, which then loops back to step 1.

## Project Structure

```
0-Shell/
├── Cargo.toml
├── Cargo.lock
├── README.md
└── src/
    ├── main.rs            Entry point: REPL loop, prompt, read, dispatch
    ├── shell.rs           Terminal reset helper
    ├── parser.rs          Quote-aware command-line tokenizer
    ├── error.rs           Shell/command error types
    └── commands/
        ├── mod.rs         Command dispatcher
        ├── echo.rs
        ├── pwd.rs
        ├── cd.rs
        ├── mkdir.rs
        ├── cat.rs
        ├── cp.rs
        ├── mv.rs
        ├── rm.rs
        ├── ls.rs
        └── utils.rs       Shared path-resolution helpers used by cp/mv
```

## Requirements

- Rust edition 2024 — requires **rustc 1.85 or newer** (install/update via
  [rustup](https://rustup.rs)).

## Build & Run

```sh
# Build and run in one step
cargo run

# Or build an optimized binary and run it directly
cargo build --release
./target/release/shell
```