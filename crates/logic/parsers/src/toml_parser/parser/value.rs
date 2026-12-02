//! The right-hand side of `key = value`: strings, numbers, arrays and inline
//! tables. Anything else, dates included, is kept as a string.

use serde_json::{Map, Value};

pub(super) mod string;

use self::string::{
    check_after_string, find_basic_string_end, find_triple_end, skip_string, split_string,
    unescape_basic_string,
};
use super::{parse_table_key, set_dotted_key};
use crate::{json, limits};

/// `line_index` counts from 0. A pair in an inline table passes 0, so its
/// error names line 1. `depth` is how many tables and arrays enclose the pair,
/// which is bounded.
pub(super) fn parse_key_value(
    line: &str,
    line_index: usize,
    depth: usize,
) -> Result<(Vec<String>, Value), String> {
    let (key, value) = split_at_equals(line)
        .ok_or_else(|| format!("Line {}: expected '=' in key-value pair", line_index + 1))?;
    let key_path = parse_table_key(key.trim())?;
    // `a.b.c = v` puts `v` two levels deeper than `a = v`.
    let depth = depth + key_path.len().saturating_sub(1);
    limits::check_depth(depth)?;
    let value = parse_value(strip_comment(value.trim()), depth)?;
    Ok((key_path, value))
}

/// Splits at the first `=` that is not inside a string.
fn split_at_equals(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'"' | b'\'' => at = skip_string(line, at),
            b'=' => {
                let (before, after) = line.split_at_checked(at)?;
                return Some((before, after.strip_prefix('=')?));
            }
            _ => at += 1,
        }
    }
    None
}

/// Drops a ` # comment` after a bare value. A value that starts like a string,
/// an array or an inline table is left alone.
fn strip_comment(value: &str) -> &str {
    if value.starts_with(['"', '\'', '[', '{']) {
        return value;
    }
    value
        .split_once(" #")
        .map_or(value, |(before, _)| before.trim())
}

fn parse_value(text: &str, depth: usize) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let text = text.trim();
    if text.is_empty() {
        return Err("Empty value".into());
    }

    // Triple-quoted strings, when the whole value is on this line.
    if let Some(inner) = text.strip_prefix("\"\"\"") {
        let end = find_triple_end(inner, true).ok_or("Unterminated string")?;
        let (string, after) = split_string(inner, end, 3)?;
        check_after_string(after)?;
        return Ok(Value::String(unescape_basic_string(string)?));
    }
    if let Some(inner) = text.strip_prefix("'''") {
        let end = find_triple_end(inner, false).ok_or("Unterminated literal string")?;
        let (string, after) = split_string(inner, end, 3)?;
        check_after_string(after)?;
        return Ok(Value::String(string.to_string()));
    }

    if let Some(inner) = text.strip_prefix('"') {
        let (end, closed) = find_basic_string_end(inner);
        if !closed {
            return Err("Unterminated string".into());
        }
        let (string, after) = split_string(inner, end, 1)?;
        check_after_string(after)?;
        return Ok(Value::String(unescape_basic_string(string)?));
    }
    if let Some(inner) = text.strip_prefix('\'') {
        let (string, after) = inner
            .split_once('\'')
            .ok_or("Unterminated literal string")?;
        check_after_string(after)?;
        return Ok(Value::String(string.to_string()));
    }

    match text {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ if text.starts_with('[') => parse_array(text, depth),
        _ if text.starts_with('{') => parse_inline_table(text, depth),
        // Underscores may separate digits.
        _ => {
            Ok(json::number(&text.replace('_', ""))
                .unwrap_or_else(|| Value::String(text.to_string())))
        }
    }
}

/// The comma-separated items between `open` and `close`.
fn items(text: &str, open: char, close: char) -> Option<impl Iterator<Item = &str>> {
    let inner = text.strip_prefix(open)?.strip_suffix(close)?;
    Some(
        split_top_level(inner)
            .into_iter()
            .map(str::trim)
            .filter(|item| !item.is_empty()),
    )
}

/// Splits at each comma that is outside strings, brackets and braces.
fn split_top_level(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    let mut at = 0;

    // Every byte tested below is ASCII, so each `at` is a char boundary.
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'"' | b'\'' => {
                at = skip_string(text, at);
                continue;
            }
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                parts.extend(text.get(start..at));
                start = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    if start < text.len() {
        parts.extend(text.get(start..));
    }
    parts
}

fn parse_array(text: &str, depth: usize) -> Result<Value, String> {
    let mut array = Vec::new();
    // A loop, not `collect`: its frames would halve how deep arrays can nest.
    for item in items(text, '[', ']').ok_or("Invalid array")? {
        array.push(parse_value(item, depth + 1)?);
    }
    Ok(Value::Array(array))
}

fn parse_inline_table(text: &str, depth: usize) -> Result<Value, String> {
    let mut table = Map::new();
    for pair in items(text, '{', '}').ok_or("Invalid inline table")? {
        let (key_path, value) = parse_key_value(pair, 0, depth + 1)?;
        set_dotted_key(&mut table, &key_path, value)?;
    }
    Ok(Value::Object(table))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(text: &str) -> Vec<&str> {
        split_top_level(text)
    }

    #[test]
    fn splits_only_at_top_level_commas() {
        assert_eq!(parts("1, 2"), ["1", " 2"]);
        assert_eq!(parts("[1,2],{a=1,b=2},3"), ["[1,2]", "{a=1,b=2}", "3"]);
        assert_eq!(parts("\"a,b\",'c,\"d',e"), ["\"a,b\"", "'c,\"d'", "e"]);
        assert_eq!(parts("],[,"), ["],["]);
    }

    #[test]
    fn splits_at_the_first_equals_outside_quotes() {
        assert_eq!(split_at_equals("a = b = c"), Some(("a ", " b = c")));
        assert_eq!(split_at_equals("\"a=b\" = 1"), Some(("\"a=b\" ", " 1")));
        assert_eq!(split_at_equals("'a\"=' = 1"), Some(("'a\"=' ", " 1")));
        assert_eq!(split_at_equals("\"a = 1"), None);
        assert_eq!(split_at_equals("a"), None);
    }
}
