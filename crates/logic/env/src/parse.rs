//! A `.env` source, line by line (`main`'s `parseEnv`).

use crate::text::trim;

/// What a `.env` source holds: each `KEY=value` line in order, and a warning
/// for each line that is neither one nor blank nor a comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub entries: Vec<(String, String)>,
    pub warnings: Vec<String>,
}

/// Reads `input`. A line is trimmed, and is skipped if it is empty or starts
/// with `#`. Otherwise the text before its first `=` is the key, and the rest
/// the value, which loses a pair of matching `"` or `'` around it. A line with
/// no `=`, or a key that is empty, is not an entry but a warning that names
/// its line.
pub fn parse_env(input: &str) -> Result<Parsed, String> {
    if trim(input).is_empty() {
        return Err("Empty input".to_owned());
    }
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    for (place, raw) in input.split('\n').enumerate() {
        let line = trim(raw);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let number = place + 1;
        let Some((key, value)) = line.split_once('=') else {
            warnings.push(format!("Line {number}: malformed (no = sign)"));
            continue;
        };
        let (key, value) = (trim(key), unquoted(trim(value)));
        if key.is_empty() {
            warnings.push(format!("Line {number}: empty key"));
            continue;
        }
        entries.push((key.to_owned(), value.to_owned()));
    }
    Ok(Parsed { entries, warnings })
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
