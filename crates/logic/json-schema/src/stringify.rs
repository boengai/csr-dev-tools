//! `JSON.stringify(value, null, 2)`.

use serde_json::{Map, Value};

use crate::number::js_number;

/// The most that is written, in bytes. The indent grows with the depth, so
/// input under [`MAX_INPUT_BYTES`](crate::MAX_INPUT_BYTES) can make hundreds of
/// times its size when it is wide at the depth limit.
pub const MAX_OUTPUT_BYTES: usize = 4 << 20;

/// `JSON.stringify(value, null, 2)`, or `None` for text that would pass
/// [`MAX_OUTPUT_BYTES`] before its last line.
pub(crate) fn stringify(value: &Value) -> Option<String> {
    let mut out = String::new();
    write(value, 0, &mut out)?;
    // The closing lines are written after the last check.
    (out.len() <= MAX_OUTPUT_BYTES).then_some(out)
}

/// A new line and its indent, or `None` once the text is past its limit.
fn line(level: usize, out: &mut String) -> Option<()> {
    if out.len() > MAX_OUTPUT_BYTES {
        return None;
    }
    out.push('\n');
    out.extend(std::iter::repeat_n(' ', level * 2));
    Some(())
}

pub(crate) fn write(value: &Value, level: usize, out: &mut String) -> Option<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => out.push_str(&js_number(number.as_f64().unwrap_or(f64::NAN))),
        Value::String(text) => quote(text, out),
        Value::Array(items) => return write_items(items, level, out),
        Value::Object(members) => return write_members(members, level, out),
    }
    Some(())
}

/// An array: `[]` when empty, otherwise one item to a line.
fn write_items(items: &[Value], level: usize, out: &mut String) -> Option<()> {
    if items.is_empty() {
        out.push_str("[]");
        return Some(());
    }
    out.push('[');
    for (place, item) in items.iter().enumerate() {
        out.push_str(if place > 0 { "," } else { "" });
        line(level + 1, out)?;
        write(item, level + 1, out)?;
    }
    line(level, out)?;
    out.push(']');
    Some(())
}

/// An object: `{}` when empty, otherwise one member to a line.
fn write_members(members: &Map<String, Value>, level: usize, out: &mut String) -> Option<()> {
    if members.is_empty() {
        out.push_str("{}");
        return Some(());
    }
    out.push('{');
    for (place, (key, item)) in in_order(members).into_iter().enumerate() {
        out.push_str(if place > 0 { "," } else { "" });
        line(level + 1, out)?;
        quote(key, out);
        out.push_str(": ");
        write(item, level + 1, out)?;
    }
    line(level, out)?;
    out.push('}');
    Some(())
}

/// The members as a JavaScript object keeps them: the keys that are array
/// indices (`"0"`, `"17"`, not `"01"`) first, from the lowest, then the rest as
/// they were written. A key written twice stays where it first was, with the
/// last value, which the map already does.
fn in_order(members: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let (mut indices, others): (Vec<_>, Vec<_>) = members
        .iter()
        .map(|(key, item)| (index_of(key), key, item))
        .partition(|(index, ..)| index.is_some());
    indices.sort_by_key(|(index, ..)| *index);
    indices
        .into_iter()
        .chain(others)
        .map(|(_, key, item)| (key, item))
        .collect()
}

/// The array index a key spells: no sign, no leading zero, below 2³² − 1.
fn index_of(key: &str) -> Option<u32> {
    let plain =
        key == "0" || (!key.starts_with('0') && key.bytes().all(|byte| byte.is_ascii_digit()));
    plain
        .then(|| key.parse::<u32>().ok())
        .flatten()
        .filter(|index| *index != u32::MAX)
}

/// A string as `JSON.stringify` quotes it: the escapes JSON names, the other
/// control characters as `\u` and four lower-case digits, the rest as it is.
fn quote(text: &str, out: &mut String) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control < ' ' => escape(control, out),
            other => out.push(other),
        }
    }
    out.push('"');
}

/// `\u` and four lower-case hex digits.
fn escape(control: char, out: &mut String) {
    out.push_str("\\u00");
    for shift in [4, 0] {
        out.extend(char::from_digit(u32::from(control) >> shift & 0xf, 16));
    }
}
