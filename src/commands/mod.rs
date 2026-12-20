use crate::error::ShellError;

mod help;
mod echo;
mod pwd;
mod cd;
mod mkdir;
mod cat;
mod cp;
mod mv;
mod rm;
mod ls;
mod utils;

const COMMANDS: [&str; 11] = ["help", "echo", "pwd", "cd", "mkdir", "cat", "cp", "mv", "rm", "ls", "exit"];

pub fn exec(cmd: &str, args: Vec<String>) -> Result<(), ShellError> {
    match cmd {
        "help" => help::run(),
        "echo" => echo::run(args),
        "pwd" => pwd::run(),
        "cd" => cd::run(args),
        "mkdir" => mkdir::run(args),
        "cat" => cat::run(args),
        "cp" => cp::run(args),
        "mv" => mv::run(args),
        "rm" => rm::run(args),
        "ls" => ls::run(args),
        _ => Err(ShellError::with_hint("osh", &format!("command not found: {}", cmd), &suggest(cmd))),
    }
}

/// Points at the closest built-in when the user likely made a typo.
fn suggest(cmd: &str) -> String {
    let closest = COMMANDS.iter()
        // score each built-in by how many edits away it is
        .map(|name| (edit_distance(cmd, name), name))
        .min();

    match closest {
        Some((distance, name)) if distance <= 2 => format!("did you mean '{}'?", name),
        _ => "type 'help' to see available commands".to_string(),
    }
}

/// Levenshtein distance: fewest single-character edits turning `a` into `b`.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();

    for (i, ca) in a.chars().enumerate() {
        let mut row = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitute = prev[j] + usize::from(ca != *cb);
            row.push(substitute.min(prev[j + 1] + 1).min(row[j] + 1));
        }
        prev = row;
    }
    prev[b.len()]
}
