use crate::error::ShellError;

/// The result of a successful parse: command name + argument list.
pub type ParsedCommand = (String, Vec<String>);

/// Tracks where the scanner is in the input stream.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    /// Outside any quotes — whitespace delimits tokens.
    Normal,
    /// Inside `"…"` — whitespace is literal, single-quotes are literal.
    InDoubleQuote,
    /// Inside `'…'` — whitespace is literal, double-quotes are literal.
    InSingleQuote,
}

/// Character-by-character state-machine parser.
///
/// * Returns `Ok(None)` for blank / whitespace-only input.
/// * Returns `Ok(Some((cmd, args)))` on success.
/// * Returns `Err` immediately if the input ends with an unclosed quote.
///
/// No continuation prompt is ever issued — unclosed quotes are a hard error.
pub fn parse(input: &str) -> Result<Option<ParsedCommand>, ShellError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut state = State::Normal;
    // Track whether the current token was opened by a quote (so that an
    // empty quoted string like `""` still produces an empty-string token).
    let mut token_has_quotes = false;

    for ch in trimmed.chars() {
        match state {
            // ── Normal (unquoted) context ──────────────────────────
            State::Normal => match ch {
                '"' => {
                    state = State::InDoubleQuote;
                    token_has_quotes = true;
                }
                '\'' => {
                    state = State::InSingleQuote;
                    token_has_quotes = true;
                }
                ' ' | '\t' => {
                    // Flush the current token (if any).
                    if !current.is_empty() || token_has_quotes {
                        tokens.push(std::mem::take(&mut current));
                        token_has_quotes = false;
                    }
                    // Consecutive whitespace is silently skipped.
                }
                _ => {
                    current.push(ch);
                }
            },

            // ── Inside double quotes ───────────────────────────────
            State::InDoubleQuote => match ch {
                '"' => {
                    // Closing double-quote → back to normal.
                    state = State::Normal;
                }
                _ => {
                    // Everything else (including `'`, spaces) is literal.
                    current.push(ch);
                }
            },

            // ── Inside single quotes ───────────────────────────────
            State::InSingleQuote => match ch {
                '\'' => {
                    // Closing single-quote → back to normal.
                    state = State::Normal;
                }
                _ => {
                    // Everything else (including `"`, spaces) is literal.
                    current.push(ch);
                }
            },
        }
    }

    // ── Post-loop: detect unclosed quotes ──────────────────────────
    if state != State::Normal {
        return Err(ShellError::UnclosedQuote);
    }

    // Flush any trailing token.
    if !current.is_empty() || token_has_quotes {
        tokens.push(current);
    }

    // Guard (should be unreachable after the `is_empty()` check above).
    if tokens.is_empty() {
        return Ok(None);
    }

    let cmd = tokens.remove(0);
    Ok(Some((cmd, tokens)))
}
