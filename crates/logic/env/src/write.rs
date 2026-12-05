//! A JSON object as `.env` text (`main`'s `jsonToEnv` and `yamlToEnv`).

use serde_json::Value;

use crate::order::as_javascript;
use crate::text::{is_space, number_text, trim};

/// The JSON object as `.env` text.
pub fn json_to_env(input: &str) -> Result<String, String> {
    if trim(input).is_empty() {
        return Err("Empty input".to_owned());
    }
    // Not trimmed: `JSON.parse` takes no whitespace but JSON's own.
    let value = serde_json::from_str(input).map_err(|error| error.to_string())?;
    object_to_env(&value, "Input must be a JSON object")
}

/// The JSON that a YAML mapping was read as, as `.env` text. A source that is
/// not a mapping gives the same message as a YAML that does not parse.
pub fn mapping_to_env(json: &str) -> Result<String, String> {
    const NOT_A_MAPPING: &str = "Input must be a YAML mapping";
    let value = serde_json::from_str(json).map_err(|error| {
        // A mapping nested as deep as the parser's limit has a nested value, which
        // `serde_json` stops short of reading; it cannot say which.
        if error.to_string().starts_with("recursion limit exceeded") {
            "A value is nested too deeply — .env only supports flat key=value pairs".to_owned()
        } else {
            NOT_A_MAPPING.to_owned()
        }
    })?;
    object_to_env(&value, NOT_A_MAPPING)
}

fn object_to_env(value: &Value, not_an_object: &str) -> Result<String, String> {
    let Value::Object(object) = value else {
        return Err(not_an_object.to_owned());
    };
    let entries = as_javascript(
        object
            .iter()
            .map(|(key, value)| (key.clone(), value))
            .collect(),
    );
    let mut lines = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        let text = match value {
            Value::Null => String::new(),
            Value::Bool(flag) => flag.to_string(),
            Value::Number(number) => number_text(number.as_f64().unwrap_or_default()),
            Value::String(text) => text.clone(),
            Value::Array(_) | Value::Object(_) => {
                return Err(format!(
                    "Value for \"{key}\" is a nested object/array — .env only supports flat key=value pairs"
                ));
            }
        };
        let key = if key_needs_quoting(&key) {
            format!("\"{}\"", escaped(&key))
        } else {
            key
        };
        lines.push(if needs_quoting(&text) {
            format!("{key}=\"{}\"", escaped(&text))
        } else {
            format!("{key}={text}")
        });
    }
    Ok(lines.join("\n"))
}

/// `text` as the inside of a double-quoted value: what `parse_env` reads back
/// as `text`, on one line.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Whether the value is empty, or holds a space, a quote, `#`, `=` or `\`.
fn needs_quoting(text: &str) -> bool {
    text.is_empty() || text.chars().any(|c| is_space(c) || "\"'#=\\".contains(c))
}

/// Whether the key would not read back as itself: it holds `=` or a line break
/// (the line is split there), has space at either end (it is trimmed), or starts
/// with `#` (a comment) or a quote (a quoted key). An empty key is no entry
/// either way, and stays as `main` writes it.
fn key_needs_quoting(key: &str) -> bool {
    key.chars().any(|c| matches!(c, '=' | '\n' | '\r'))
        || key
            .chars()
            .next()
            .is_some_and(|c| is_space(c) || "#\"'".contains(c))
        || key.chars().next_back().is_some_and(is_space)
}
