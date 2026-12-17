//! A `.env` source, an entry at a time (`main`'s `parseEnv`, which reads a line
//! at a time, with the quoted forms of `dotenv` on top).

use crate::quoted;
use crate::text::{trim, trim_start};

/// What a `.env` source holds: each `KEY=value` entry in order, and a warning
/// for each line that is neither one nor blank nor a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub entries: Vec<(String, String)>,
    pub warnings: Vec<String>,
}

/// Reads `input`. A line is trimmed, and is skipped if it is empty or starts
/// with `#`. Otherwise the text before its first `=` is the key, and the rest
/// the value, which loses a pair of matching `"` or `'` around it. A key that
/// starts with a quote ends at the matching one (`"a=b"=c`). A value that
/// starts with a quote and whose closing quote ends a line may span lines, and
/// holds `\n`, `\r`, `\\` and `\"` as escapes when it is double-quoted. A line
/// with no `=`, or a key that is empty, is not an entry but a warning that
/// names its line.
pub fn parse_env(input: &str) -> Result<Parsed, String> {
    if trim(input).is_empty() {
        return Err("Empty input".to_owned());
    }
    let lines: Vec<&str> = input.split('\n').collect();
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    // The first line not yet read: a quoted value takes the lines it spans.
    let mut resume = 0;
    for (place, raw) in lines.iter().enumerate() {
        if place < resume {
            continue;
        }
        let number = place + 1;
        let line = trim(raw);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = split(trim_start(raw)) else {
            warnings.push(format!("Line {number}: malformed (no = sign)"));
            continue;
        };
        if key.is_empty() {
            warnings.push(format!("Line {number}: empty key"));
            continue;
        }
        let (value, used) = quoted::value(value, &lines[number..])
            .unwrap_or_else(|| (unquoted(trim(value)).to_owned(), 0));
        resume = number + used;
        entries.push((key, value));
    }
    Ok(Parsed { entries, warnings })
}

/// The key of a line that starts at its first character, and the text after
/// its `=`, which starts at the first character that is not space.
fn split(line: &str) -> Option<(String, &str)> {
    if let Some((key, value)) = quoted::key(line) {
        return Some((key, trim_start(value)));
    }
    let (key, value) = line.split_once('=')?;
    Some((trim(key).to_owned(), trim_start(value)))
}

/// `value` without the `"` or `'` it starts and ends with: a lone quote is
/// both, and leaves nothing.
fn unquoted(value: &str) -> &str {
    let quoted = ['"', '\'']
        .iter()
        .any(|quote| value.starts_with(*quote) && value.ends_with(*quote));
    if !quoted {
        return value;
    }
    value.get(1..value.len() - 1).unwrap_or_default()
}
