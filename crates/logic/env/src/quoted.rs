//! The quoted forms of a `.env` source: a key in quotes, and a value in quotes
//! that may run over several lines.

use crate::text::{trim, trim_start};

/// The key of a line that starts with a quote, and what follows its `=`. A
/// key ends at its closing quote on the same line, and `=` follows it, with
/// space between allowed. `None` for any other line.
pub(crate) fn key(line: &str) -> Option<(String, &str)> {
    let quote = line.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let mut key = String::new();
    let rest = close(line.strip_prefix(quote)?, quote, &mut key)?;
    let value = trim_start(rest).strip_prefix('=')?;
    Some((key, value))
}

/// The quoted value that `text` starts with, which may go on over `next`, and
/// how many of `next` it took. `None` when `text` does not start with a quote,
/// the quote never closes, or something other than space follows the closing
/// quote: the value is then read as `main` reads it, a line at a time.
///
/// Every call stops at the first closing quote it finds, and a quote never
/// closes before the call after it starts, so a source is read in linear time.
pub(crate) fn value(text: &str, next: &[&str]) -> Option<(String, usize)> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let mut out = String::new();
    let mut segment = text.strip_prefix(quote)?;
    let mut following = next.iter();
    let mut used = 0;
    loop {
        // A carriage return before a line feed is part of the line break.
        let line = segment.strip_suffix('\r').unwrap_or(segment);
        if let Some(rest) = close(line, quote, &mut out) {
            return trim(rest).is_empty().then_some((out, used));
        }
        out.push('\n');
        segment = following.next()?;
        used += 1;
    }
}

/// Appends `segment` to `out` up to the closing `quote`, which it takes, and
/// gives what follows it. A double-quoted segment has `\n`, `\r`, `\\` and
/// `\"` as escapes; any other backslash is text. A single-quoted one has none.
fn close<'a>(segment: &'a str, quote: char, out: &mut String) -> Option<&'a str> {
    let mut chars = segment.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            c if c == quote => return segment.get(at + c.len_utf8()..),
            '\\' if quote == '"' => match chars.clone().next() {
                Some((_, escaped @ ('\\' | '"'))) => {
                    out.push(escaped);
                    chars.next();
                }
                Some((_, 'n')) => {
                    out.push('\n');
                    chars.next();
                }
                Some((_, 'r')) => {
                    out.push('\r');
                    chars.next();
                }
                _ => out.push('\\'),
            },
            c => out.push(c),
        }
    }
    None
}
