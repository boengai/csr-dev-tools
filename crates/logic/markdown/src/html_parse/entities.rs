//! The few character references the reader knows.

/// An entity name is given up on once it is longer than this, in bytes.
const LONGEST_NAME: usize = 10;

pub(super) fn decode(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            result.push(c);
            continue;
        }
        let mut name = String::new();
        while let Some(&next) = chars.peek() {
            if next == ';' {
                chars.next();
                break;
            }
            if matches!(next, '&' | '<' | ' ') || name.len() > LONGEST_NAME {
                break;
            }
            name.push(next);
            chars.next();
        }
        match name.as_str() {
            "amp" => result.push('&'),
            "lt" => result.push('<'),
            "gt" => result.push('>'),
            "quot" => result.push('"'),
            "apos" => result.push('\''),
            "nbsp" => result.push('\u{00A0}'),
            // Kept as written, except that its `;` is lost.
            _ => {
                result.push('&');
                result.push_str(&name);
            }
        }
    }
    result
}
