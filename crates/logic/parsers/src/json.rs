//! The JSON that the converters read and write, and the numbers that XML, TOML
//! and YAML text holds.

use serde_json::{Number, Value};

/// Parses JSON that the user typed.
pub(crate) fn parse_document(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }
    serde_json::from_str(trimmed).map_err(|e| e.to_string())
}

pub(crate) fn to_pretty(value: &Value) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

/// `text` as an integer, or else as a finite float.
pub(crate) fn number(text: &str) -> Option<Value> {
    if let Ok(integer) = text.parse::<i64>() {
        return Some(integer.into());
    }
    let float = text.parse::<f64>().ok()?;
    Number::from_f64(float).map(Value::Number)
}
