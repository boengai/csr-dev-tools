//! The right-hand side of `key = value`: strings, numbers, arrays and inline
//! tables. Anything else, dates included, is kept as a string.

use serde_json::{Map, Value};

use super::{parse_table_key, set_dotted_key};
use crate::json;

/// `line_index` counts from 0. A pair in an inline table passes 0, so its
/// error names line 1.
pub(super) fn parse_key_value(
    line: &str,
    line_index: usize,
) -> Result<(Vec<String>, Value), String> {
    let (key, value) = split_at_equals(line)
        .ok_or_else(|| format!("Line {}: expected '=' in key-value pair", line_index + 1))?;
    let key_path = parse_table_key(key.trim())?;
    let value = parse_value(strip_comment(value.trim()))?;
    Ok((key_path, value))
}

/// Splits at the first `=` that is not inside quotes.
fn split_at_equals(line: &str) -> Option<(&str, &str)> {
    let mut quote = None;
    line.split_once(|c: char| {
        if let Some(open) = quote {
            if c == open {
                quote = None;
            }
            return false;
        }
        if c == '"' || c == '\'' {
            quote = Some(c);
        }
        c == '='
    })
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

fn parse_value(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Empty value".into());
    }

    // A string ends at its next quote, and what follows it is dropped.
    if let Some(rest) = text.strip_prefix('"') {
        let (string, _) = rest.split_once('"').ok_or("Unterminated string")?;
        return Ok(Value::String(unescape(string)));
    }
    if let Some(rest) = text.strip_prefix('\'') {
        let (string, _) = rest.split_once('\'').ok_or("Unterminated literal string")?;
        return Ok(Value::String(string.to_string()));
    }

    match text {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ if text.starts_with('[') => parse_array(text),
        _ if text.starts_with('{') => parse_inline_table(text),
        // Underscores may separate digits.
        _ => {
            Ok(json::number(&text.replace('_', ""))
                .unwrap_or_else(|| Value::String(text.to_string())))
        }
    }
}

fn unescape(text: &str) -> String {
    text.replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\\\", "\\")
        .replace("\\\"", "\"")
}

/// The comma-separated items between `open` and `close`.
fn items(text: &str, open: char, close: char) -> Option<impl Iterator<Item = &str>> {
    let inner = text.strip_prefix(open)?.strip_suffix(close)?;
    Some(
        split_top_level(inner)
            .map(str::trim)
            .filter(|item| !item.is_empty()),
    )
}

/// Splits at each comma that is outside quotes, brackets and braces.
fn split_top_level(text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_i32;
    let mut quote = None;
    text.split(move |c: char| {
        if let Some(open) = quote {
            if c == open {
                quote = None;
            }
            return false;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ',' => return depth == 0,
            _ => {}
        }
        false
    })
}

fn parse_array(text: &str) -> Result<Value, String> {
    let mut array = Vec::new();
    // A loop, not `collect`: its frames would halve how deep arrays can nest.
    for item in items(text, '[', ']').ok_or("Invalid array")? {
        array.push(parse_value(item)?);
    }
    Ok(Value::Array(array))
}

fn parse_inline_table(text: &str) -> Result<Value, String> {
    let mut table = Map::new();
    for pair in items(text, '{', '}').ok_or("Invalid inline table")? {
        let (key_path, value) = parse_key_value(pair, 0)?;
        set_dotted_key(&mut table, &key_path, value)?;
    }
    Ok(Value::Object(table))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(text: &str) -> Vec<&str> {
        split_top_level(text).collect()
    }

    #[test]
    fn splits_only_at_top_level_commas() {
        assert_eq!(parts("1, 2"), ["1", " 2"]);
        assert_eq!(parts("[1,2],{a=1,b=2},3"), ["[1,2]", "{a=1,b=2}", "3"]);
        assert_eq!(parts("\"a,b\",'c,\"d',e"), ["\"a,b\"", "'c,\"d'", "e"]);
        assert_eq!(parts("],[,"), ["],[", ""]);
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
