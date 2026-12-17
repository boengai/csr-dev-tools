//! Writes a JSON object as TOML.

use serde_json::{Map, Value};

/// The root's plain values come first. Then its objects follow as `[tables]`,
/// and its arrays of objects as `[[arrays of tables]]`. Headers are not quoted.
pub(super) fn value_to_toml(value: &Value) -> Result<String, String> {
    let Value::Object(root) = value else {
        return Err("TOML root must be an object".into());
    };
    let mut out = String::new();
    let mut tables = Vec::new();

    for (key, value) in root {
        if let Value::Object(table) = value {
            tables.push((format!("[{key}]"), table));
        } else if let Some(array_tables) = tables_of(value) {
            let header = format!("[[{key}]]");
            tables.extend(
                array_tables
                    .into_iter()
                    .map(|table| (header.clone(), table)),
            );
        } else {
            pair_line(&mut out, key, value);
        }
    }

    for (header, table) in tables {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&header);
        out.push('\n');
        for (key, value) in table {
            pair_line(&mut out, key, value);
        }
    }

    Ok(out)
}

/// The tables of an array that holds only objects. An empty array is one, with
/// no tables, so it writes nothing.
fn tables_of(value: &Value) -> Option<Vec<&Map<String, Value>>> {
    value.as_array()?.iter().map(Value::as_object).collect()
}

fn pair_line(out: &mut String, key: &str, value: &Value) {
    out.push_str(&pair(key, value));
    out.push('\n');
}

fn pair(key: &str, value: &Value) -> String {
    format!("{} = {}", toml_key(key), inline_value(value))
}

/// TOML has no `null`, so it is written as an empty string.
fn inline_value(value: &Value) -> String {
    match value {
        Value::String(text) => format!("\"{}\"", escape_string(text)),
        Value::Null => "\"\"".to_string(),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(inline_value).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(table) => {
            let pairs: Vec<String> = table.iter().map(|(key, value)| pair(key, value)).collect();
            format!("{{{}}}", pairs.join(", "))
        }
        _ => value.to_string(),
    }
}

fn escape_string(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('\r', "\\r")
}

/// An empty key is written bare, as nothing.
fn toml_key(key: &str) -> String {
    if key
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        key.to_string()
    } else {
        format!("\"{}\"", escape_string(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn simple_object() {
        let value = json!({"name": "John", "age": 30});
        assert_eq!(
            value_to_toml(&value).as_deref(),
            Ok("name = \"John\"\nage = 30\n")
        );
    }

    #[test]
    fn table_section() {
        let value = json!({"server": {"host": "localhost", "port": 8080}});
        assert_eq!(
            value_to_toml(&value).as_deref(),
            Ok("[server]\nhost = \"localhost\"\nport = 8080\n")
        );
    }
}
