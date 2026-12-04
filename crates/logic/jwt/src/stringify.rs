//! `JSON.stringify(value, null, 2)`.

use crate::json::{Object, Utf16, Value, number_text};

/// `JSON.stringify(object, null, 2)`.
pub(crate) fn stringify(object: &Object) -> String {
    let mut out = String::new();
    write_object(object, 0, &mut out);
    out
}

fn indent(level: usize, out: &mut String) {
    out.push('\n');
    out.extend(std::iter::repeat_n(' ', level * 2));
}

fn write(value: &Value, level: usize, out: &mut String) {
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
                indent(level + 1, out);
                write(item, level + 1, out);
            }
            indent(level, out);
            out.push(']');
        }
        Value::Object(object) => write_object(object, level, out),
    }
}

fn write_object(object: &Object, level: usize, out: &mut String) {
    let entries = object.ordered();
    if entries.is_empty() {
        out.push_str("{}");
        return;
    }
    out.push('{');
    for (place, (key, item)) in entries.into_iter().enumerate() {
        if place > 0 {
            out.push(',');
        }
        indent(level + 1, out);
        quote(key, out);
        out.push_str(": ");
        write(item, level + 1, out);
    }
    indent(level, out);
    out.push('}');
}

/// A string quoted as `JSON.stringify` quotes it: the escapes JSON names, the
/// other control characters and a lone surrogate as `\u` and four lower-case
/// digits, and everything else as it is.
fn quote(text: &Utf16, out: &mut String) {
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
fn escape(unit: u32, out: &mut String) {
    out.push_str("\\u");
    for shift in [12, 8, 4, 0] {
        out.extend(char::from_digit(unit >> shift & 0xf, 16));
    }
}
