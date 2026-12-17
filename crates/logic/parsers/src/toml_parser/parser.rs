//! Reads a TOML document line by line: table headers and key-value pairs.

mod value;

use serde_json::{Map, Value};

use crate::limits;

pub(super) fn toml_to_value(input: &str) -> Result<Value, String> {
    if input.trim().is_empty() {
        return Err("Empty input".into());
    }

    let mut root = Map::new();
    let mut current_table: Vec<String> = Vec::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        let line_number = index + 1;

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(header) = line.strip_prefix("[[") {
            let (name, _) = header
                .split_once("]]")
                .ok_or_else(|| format!("Line {line_number}: unterminated array of tables"))?;
            current_table = parse_table_key(name)?;
            add_array_table(&mut root, &current_table, line_number)?;
        } else if let Some(header) = line.strip_prefix('[') {
            let (name, _) = header
                .split_once(']')
                .ok_or_else(|| format!("Line {line_number}: unterminated table header"))?;
            current_table = parse_table_key(name)?;
            table_mut(&mut root, &current_table)?;
        } else {
            let (key_path, value) = value::parse_key_value(line, index, current_table.len())?;
            let table = table_mut(&mut root, &current_table)?;
            set_dotted_key(table, &key_path, value)?;
        }
    }

    Ok(Value::Object(root))
}

/// The parts of a dotted key. A quoted part is read as a string is: a basic
/// one decodes its escapes, a literal one is taken as written.
fn parse_table_key(key: &str) -> Result<Vec<String>, String> {
    let keys = key
        .split('.')
        .map(|part| {
            let part = part.trim();
            if let Some(inner) = quoted(part, '"') {
                value::string::unescape_basic_string(inner)
            } else if let Some(inner) = quoted(part, '\'') {
                Ok(inner.to_string())
            } else {
                Ok(part.to_string())
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    // A dotted key is that many levels of tables.
    limits::check_depth(keys.len())?;
    Ok(keys)
}

/// What `text` holds between a pair of `quote`s that are its two ends.
fn quoted(text: &str, quote: char) -> Option<&str> {
    text.strip_prefix(quote)?.strip_suffix(quote)
}

fn child_or_insert<'a>(
    table: &'a mut Map<String, Value>,
    key: &str,
    new: fn() -> Value,
) -> &'a mut Value {
    table.entry(key).or_insert_with(new)
}

fn empty_table() -> Value {
    Value::Object(Map::new())
}

/// The table at `path`, made if it is not there. An array of tables on the way
/// stands for its last table.
fn table_mut<'a>(
    root: &'a mut Map<String, Value>,
    path: &[String],
) -> Result<&'a mut Map<String, Value>, String> {
    let mut table = root;
    for key in path {
        table = match child_or_insert(table, key, empty_table) {
            Value::Object(child) => child,
            Value::Array(tables) => match tables.last_mut() {
                Some(Value::Object(last)) => last,
                _ => return Err(format!("Cannot navigate into array for key '{key}'")),
            },
            _ => return Err(format!("Key '{key}' is not a table")),
        };
    }
    Ok(table)
}

/// Adds an empty table to the array at `path`. Unlike [`table_mut`], it does
/// not go through an array on the way.
fn add_array_table(
    root: &mut Map<String, Value>,
    path: &[String],
    line_number: usize,
) -> Result<(), String> {
    let (parents, last) = path.split_at(path.len() - 1);
    let mut table = root;
    for key in parents {
        table = match child_or_insert(table, key, empty_table) {
            Value::Object(child) => child,
            _ => return Err(format!("Key '{key}' is not a table")),
        };
    }
    let name = &last[0];
    match child_or_insert(table, name, || Value::Array(Vec::new())) {
        Value::Array(tables) => {
            tables.push(empty_table());
            Ok(())
        }
        _ => Err(format!("Line {line_number}: expected array for [[{name}]]")),
    }
}

fn set_dotted_key(
    table: &mut Map<String, Value>,
    key_path: &[String],
    value: Value,
) -> Result<(), String> {
    let (key, rest) = (&key_path[0], &key_path[1..]);
    if rest.is_empty() {
        table.insert(key.clone(), value);
        return Ok(());
    }
    match child_or_insert(table, key, empty_table) {
        Value::Object(child) => set_dotted_key(child, rest, value),
        _ => Err(format!("Key '{key}' is not a table")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole result as compact JSON, so that key order counts too.
    fn read(input: &str) -> Result<String, String> {
        toml_to_value(input).map(|value| value.to_string())
    }

    #[test]
    fn simple_kv() {
        assert_eq!(
            read("name = \"John\"\nage = 30").as_deref(),
            Ok(r#"{"name":"John","age":30}"#)
        );
    }

    #[test]
    fn table() {
        assert_eq!(
            read("[server]\nhost = \"localhost\"\nport = 8080").as_deref(),
            Ok(r#"{"server":{"host":"localhost","port":8080}}"#)
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(read(""), Err("Empty input".to_string()));
    }

    #[test]
    fn boolean_values() {
        assert_eq!(
            read("a = true\nb = false").as_deref(),
            Ok(r#"{"a":true,"b":false}"#)
        );
    }

    #[test]
    fn inline_array() {
        assert_eq!(
            read("tags = [\"a\", \"b\", \"c\"]").as_deref(),
            Ok(r#"{"tags":["a","b","c"]}"#)
        );
    }

    #[test]
    fn unterminated_table_header() {
        assert_eq!(
            read("[invalid"),
            Err("Line 1: unterminated table header".to_string())
        );
    }
}
