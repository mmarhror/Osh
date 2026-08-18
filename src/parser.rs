use crate::error::ShellError;

pub type ParsedCommand = (String, Vec<String>);

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Normal,
    InDoubleQuote,
    InSingleQuote,
    InBacktick,
}

pub fn parse(input: &str) -> Result<Option<ParsedCommand>, ShellError> {
    if input.trim().is_empty() {
        return Ok(None);
    }

    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut state = State::Normal;
    let mut token_has_quotes = false;
    let mut escape = false;
    let mut line_continued = false;

    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if escape {
            if ch == '\n' {
                line_continued = true;
                escape = false;
                continue;
            }
            if ch == '\r' {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                line_continued = true;
                escape = false;
                continue;
            }

            line_continued = false;
            current.push(ch);
            escape = false;
            continue;
        }

        line_continued = false;

        match state {
            State::Normal =>
                match ch {
                    '\\' => {
                        escape = true;
                    }
                    '"' => {
                        state = State::InDoubleQuote;
                        token_has_quotes = true;
                    }
                    '\'' => {
                        state = State::InSingleQuote;
                        token_has_quotes = true;
                    }
                    '`' => {
                        state = State::InBacktick;
                        token_has_quotes = true;
                        current.push('`');
                    }
                    ' ' | '\t' | '\n' | '\r' => {
                        if !current.is_empty() || token_has_quotes {
                            tokens.push(std::mem::take(&mut current));
                            token_has_quotes = false;
                        }
                    }
                    _ => {
                        current.push(ch);
                    }
                }
            State::InDoubleQuote =>
                match ch {
                    '\\' => {
                        escape = true;
                    }
                    '"' => {
                        state = State::Normal;
                    }
                    _ => current.push(ch),
                }
            State::InSingleQuote =>
                match ch {
                    '\'' => {
                        state = State::Normal;
                    }
                    _ => current.push(ch), //
                }
            State::InBacktick =>
                match ch {
                    '\\' => {
                        escape = true;
                    }
                    '`' => {
                        state = State::Normal;
                        current.push('`');
                    }
                    _ => current.push(ch),
                }
        }
    }

    if escape || line_continued {
        return Err(ShellError::UnclosedQuote);
    }

    if state != State::Normal {
        return Err(ShellError::UnclosedQuote);
    }

    if !current.is_empty() || token_has_quotes {
        tokens.push(current);
    }

    if tokens.is_empty() {
        return Ok(None);
    }

    let cmd = tokens.remove(0);
    Ok(Some((cmd, tokens)))
}
