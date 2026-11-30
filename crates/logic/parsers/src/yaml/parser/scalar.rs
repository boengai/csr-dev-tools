//! A scalar: a quoted string, `null`, a boolean, a number or a bare string.

use serde_json::Value;

use crate::json;

pub(super) fn parse(text: &str) -> Result<Value, String> {
    if text == "\"" || text == "'" {
        return Err("Unterminated quoted string".into());
    }
    if let Some(inner) = unquote(text, '"').or_else(|| unquote(text, '\'')) {
        return Ok(Value::String(unescape(inner)));
    }
    Ok(match text {
        "null" | "~" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => json::number(text).unwrap_or_else(|| Value::String(text.to_string())),
    })
}

fn unquote(text: &str, quote: char) -> Option<&str> {
    text.strip_prefix(quote)?.strip_suffix(quote)
}

/// Both kinds of quote take the same escapes.
fn unescape(text: &str) -> String {
    text.replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\\\", "\\")
        .replace("\\\"", "\"")
}
