//! `JSON.stringify(value, null, 2)`.

use crate::json::{Object, Utf16, Value, number_text};

/// The most that is written of one segment, in bytes. The indent grows with
/// the depth, so a token under [`crate::MAX_TOKEN_BYTES`] of a wide array at
/// the depth limit makes hundreds of times its size: this bound is the page's.
pub(crate) const MAX_OUTPUT_BYTES: usize = 4 << 20;

/// `JSON.stringify(object, null, 2)`, or `None` for one that is written past
/// `limit` bytes before its last line.
pub(crate) fn stringify(object: &Object, limit: usize) -> Option<String> {
    let mut out = Out {
        text: String::new(),
        limit,
    };
    write_object(object, 0, &mut out)?;
    Some(out.text)
}

/// The text written, and how long it may be before it is refused.
struct Out {
    text: String,
    limit: usize,
}

impl Out {
    fn push(&mut self, character: char) {
        self.text.push(character);
    }

    fn push_str(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// A new line and its indent, or `None` once the text is past its limit.
    fn line(&mut self, level: usize) -> Option<()> {
        if self.text.len() > self.limit {
            return None;
        }
        self.text.push('\n');
        self.text.extend(std::iter::repeat_n(' ', level * 2));
        Some(())
    }
}

fn write(value: &Value, level: usize, out: &mut Out) -> Option<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => out.push_str(&number_text(*number)),
        Value::String(text) => quote(text, out),
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push('[');
            for (place, item) in items.iter().enumerate() {
                if place > 0 {
                    out.push(',');
                }
                out.line(level + 1)?;
                write(item, level + 1, out)?;
            }
            out.line(level)?;
            out.push(']');
        }
        Value::Object(object) => return write_object(object, level, out),
    }
    Some(())
}

fn write_object(object: &Object, level: usize, out: &mut Out) -> Option<()> {
    let entries = object.ordered();
    if entries.is_empty() {
        out.push_str("{}");
        return Some(());
    }
    out.push('{');
    for (place, (key, item)) in entries.into_iter().enumerate() {
        if place > 0 {
            out.push(',');
        }
        out.line(level + 1)?;
        quote(key, out);
        out.push_str(": ");
        write(item, level + 1, out)?;
    }
    out.line(level)?;
    out.push('}');
    Some(())
}

/// A string quoted as `JSON.stringify` quotes it: the escapes JSON names, the
/// other control characters and a lone surrogate as `\u` and four lower-case
/// digits, and everything else as it is.
fn quote(text: &Utf16, out: &mut Out) {
    out.push('"');
    for unit in char::decode_utf16(text.iter().copied()) {
        match unit {
            Ok('"') => out.push_str("\\\""),
            Ok('\\') => out.push_str("\\\\"),
            Ok('\u{8}') => out.push_str("\\b"),
            Ok('\u{c}') => out.push_str("\\f"),
            Ok('\n') => out.push_str("\\n"),
            Ok('\r') => out.push_str("\\r"),
            Ok('\t') => out.push_str("\\t"),
            Ok(control) if control < ' ' => escape(u32::from(control), out),
            Ok(other) => out.push(other),
            Err(lone) => escape(u32::from(lone.unpaired_surrogate()), out),
        }
    }
    out.push('"');
}

/// `\u` and four lower-case hex digits.
fn escape(unit: u32, out: &mut Out) {
    out.push_str("\\u");
    for shift in [12, 8, 4, 0] {
        if let Some(digit) = char::from_digit(unit >> shift & 0xf, 16) {
            out.push(digit);
        }
    }
}
