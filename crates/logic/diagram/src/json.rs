//! Text to a value, as `JSON.parse` reads it, and the one place that parses.

use std::borrow::Cow;

use serde::de::DeserializeOwned;

const HIGH: std::ops::RangeInclusive<u32> = 0xD800..=0xDBFF;
const LOW: std::ops::RangeInclusive<u32> = 0xDC00..=0xDFFF;

/// The code unit of a `\uXXXX` escape that starts at `at`.
fn unit_at(bytes: &[u8], at: usize) -> Option<u32> {
    let escape = bytes.get(at..at + 6)?;
    let hex = escape.strip_prefix(b"\\u")?;
    let hex = std::str::from_utf8(hex).ok()?;
    hex.bytes()
        .all(|digit| digit.is_ascii_hexdigit())
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}

/// `text` with each unpaired surrogate escape written as U+FFFD (ADR-0032
/// decision 4). `JSON.stringify` writes half an emoji as one, `JSON.parse`
/// reads it, and a Rust string cannot hold it. Every other escape, an escaped
/// backslash among them, stays as it is.
pub fn replace_lone_surrogates(text: &str) -> Cow<'_, str> {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut copied = 0;
    let mut resume = 0;
    for slash in (0..bytes.len()).filter(|&at| bytes.get(at) == Some(&b'\\')) {
        if slash < resume {
            continue;
        }
        resume = match unit_at(bytes, slash) {
            Some(unit)
                if HIGH.contains(&unit)
                    && unit_at(bytes, slash + 6).is_some_and(|next| LOW.contains(&next)) =>
            {
                slash + 12
            }
            Some(unit) if HIGH.contains(&unit) || LOW.contains(&unit) => {
                out.push_str(text.get(copied..slash).unwrap_or_default());
                out.push_str("\\ufffd");
                copied = slash + 6;
                copied
            }
            // A whole escape holds no backslash: the next one is found as it is.
            Some(_) => resume,
            None => slash + 2,
        };
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(text.get(copied..).unwrap_or_default());
    Cow::Owned(out)
}

/// What `JSON.parse` makes of `text`, or why it could not.
pub fn parse_text<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(&replace_lone_surrogates(text)).map_err(|error| error.to_string())
}
