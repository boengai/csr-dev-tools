//! The JSON form: `JSON.stringify(input).slice(1, -1)` to escape, and
//! `JSON.parse(`"${input}"`)` to unescape. Text is the inside of a JSON string
//! either way.

use std::fmt::Write;

use super::InvalidSequence;

/// What a lone surrogate, which a Rust `String` cannot hold, is on the page.
const REPLACEMENT: char = '\u{fffd}';

/// `JSON.stringify`'s string, without its quotes: `"` and `\` with a
/// backslash, the control characters as `\b`, `\f`, `\n`, `\r`, `\t` or
/// `\u00xx` in lower case, and everything else as it is (U+007F and U+2028
/// too).
pub(super) fn escape(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{8}' => escaped.push_str("\\b"),
            '\u{c}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if control < ' ' => {
                // Writing to a `String` cannot fail.
                write!(escaped, "\\u{:04x}", u32::from(control)).unwrap_or(());
            }
            other => escaped.push(other),
        }
    }
    escaped
}

/// The text a JSON string with this inside holds. It is an error where
/// `JSON.parse` would reject the string: a `"` that is not escaped, a control
/// character, a backslash with no escape after it (anything but ``" \ / b f n
/// r t`` and `u` with four hex digits), or a backslash at the end.
pub(super) fn unescape(input: &str) -> Result<String, InvalidSequence> {
    let mut text = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match ch {
            unescaped if unescaped == '"' || unescaped < ' ' => return Err(InvalidSequence),
            '\\' => {
                let (decoded, tail) = escape_sequence(chars.as_str())?;
                text.push(decoded);
                chars = tail.chars();
            }
            other => text.push(other),
        }
    }
    Ok(text)
}

/// The character the escape after a backslash stands for, and what follows.
fn escape_sequence(text: &str) -> Result<(char, &str), InvalidSequence> {
    let mut chars = text.chars();
    let named = match chars.next().ok_or(InvalidSequence)? {
        '"' => '"',
        '\\' => '\\',
        '/' => '/',
        'b' => '\u{8}',
        'f' => '\u{c}',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'u' => return unicode_escape(chars.as_str()),
        _ => return Err(InvalidSequence),
    };
    Ok((named, chars.as_str()))
}

/// The character of `XXXX`, the four hex digits after `\u`, and what follows.
/// A high surrogate takes a low one that comes next as `\uXXXX`; a surrogate
/// that has no partner is the replacement character.
fn unicode_escape(text: &str) -> Result<(char, &str), InvalidSequence> {
    let (unit, tail) = hex_unit(text).ok_or(InvalidSequence)?;
    if (0xd800..0xdc00).contains(&unit)
        && let Some((low, after)) = tail.strip_prefix("\\u").and_then(hex_unit)
        && (0xdc00..0xe000).contains(&low)
    {
        let pair = char::decode_utf16([unit, low]).next();
        return Ok((pair.and_then(Result::ok).unwrap_or(REPLACEMENT), after));
    }
    Ok((char::from_u32(u32::from(unit)).unwrap_or(REPLACEMENT), tail))
}

/// The number that the four hex digits at the start of `text` write, and what
/// follows them.
fn hex_unit(text: &str) -> Option<(u16, &str)> {
    let (digits, tail) = text.split_at_checked(4)?;
    // `from_str_radix` takes a sign, which an escape does not.
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((u16::from_str_radix(digits, 16).ok()?, tail))
}
