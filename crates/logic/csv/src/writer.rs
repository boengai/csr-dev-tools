//! The two conversions: a JSON array of objects to CSV, and CSV to JSON.

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};

/// Flatten a JSON object using dot-notation for nested keys.
/// Keys are sorted at each level. Arrays are JSON-stringified.
/// Null becomes "null". Non-object/non-array values use their string representation.
fn flatten_object(
    obj: &serde_json::Map<String, Value>,
    prefix: &str,
) -> serde_json::Result<Vec<(String, String)>> {
    let mut result = Vec::new();
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();

    for key in keys {
        let full_key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match &obj[key] {
            Value::Object(nested) => result.extend(flatten_object(nested, &full_key)?),
            Value::String(text) => result.push((full_key, text.clone())),
            other => result.push((full_key, serde_json::to_string(other)?)),
        }
    }
    Ok(result)
}

/// Escape a CSV field per RFC 4180.
/// Quote if field contains comma, double-quote, newline, or carriage return.
/// Double-quotes within the field are escaped by doubling them.
fn escape_csv_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        let escaped = value.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        value.to_string()
    }
}

/// Convert a JSON string (array of objects) to CSV.
pub fn json_to_csv(input: &str) -> Result<String, String> {
    if input.trim().is_empty() {
        return Err("Empty input".to_string());
    }

    let parsed: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;

    let Value::Array(arr) = parsed else {
        return Err("JSON must be an array of objects (e.g., [{\"name\": \"Alice\"}])".to_string());
    };

    if arr.is_empty() {
        return Err(
            "JSON array must contain at least one object (e.g., [{\"name\": \"Alice\"}])"
                .to_string(),
        );
    }

    // Validate all items are objects
    let objects = arr
        .iter()
        .map(Value::as_object)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| {
            "All array items must be objects (e.g., [{\"name\": \"Alice\"}])".to_string()
        })?;

    // Flatten all objects and collect all keys
    let mut all_keys = BTreeSet::new();
    let mut flat_rows: Vec<Vec<(String, String)>> = Vec::new();

    for obj in objects {
        let flat = flatten_object(obj, "").map_err(|e| e.to_string())?;
        // Two paths can flatten to one name (`{"a.b":1,"a":{"b":2}}`). Rather than
        // silently keep one value, refuse the input and say which key collided.
        let mut seen: HashSet<&str> = HashSet::new();
        for (key, _) in &flat {
            if !seen.insert(key.as_str()) {
                return Err(format!(
                    "Key \"{key}\" is produced by more than one path in the same object, so one value would be lost. Rename one of the keys."
                ));
            }
            all_keys.insert(key.clone());
        }
        flat_rows.push(flat);
    }

    // BTreeSet is already sorted
    let headers: Vec<String> = all_keys.into_iter().collect();
    let header_row = headers
        .iter()
        .map(|h| escape_csv_field(h))
        .collect::<Vec<_>>()
        .join(",");

    let mut lines = vec![header_row];
    for flat in &flat_rows {
        let flat_map: std::collections::HashMap<&str, &str> =
            flat.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let row = headers
            .iter()
            .map(|h| escape_csv_field(flat_map.get(h.as_str()).copied().unwrap_or("")))
            .collect::<Vec<_>>()
            .join(",");
        lines.push(row);
    }

    Ok(lines.join("\n"))
}

/// Convert CSV text to a JSON string (array of objects).
/// Keys are in header order (insertion order), not sorted.
pub fn csv_to_json(input: &str, indent: u32) -> Result<String, String> {
    if input.trim().is_empty() {
        return Err("Empty input".to_string());
    }

    let (rows, unterminated_quote) = crate::parser::parse_csv_rows_checked(input);
    // An unterminated quote swallows the rest of the input into one field.
    if unterminated_quote {
        return Err(crate::parser::UNTERMINATED_QUOTE_ERROR.to_string());
    }
    if rows.is_empty() {
        return Err("Empty input".to_string());
    }

    let headers = &rows[0];
    let data_rows = &rows[1..];

    // JSON object keys are unique, so a repeated header would overwrite the
    // earlier column's values. Refuse rather than drop data.
    let mut seen_headers: HashSet<&str> = HashSet::new();
    for header in headers {
        if !seen_headers.insert(header.as_str()) {
            return Err(format!(
                "Duplicate CSV header \"{header}\": columns with the same name cannot all be kept. Rename one of them."
            ));
        }
    }

    let mut objects: Vec<Value> = Vec::new();
    for row in data_rows {
        let mut map = serde_json::Map::new();
        for (i, header) in headers.iter().enumerate() {
            let value = row.get(i).map_or("", String::as_str);
            map.insert(header.clone(), Value::String(value.to_string()));
        }
        objects.push(Value::Object(map));
    }

    let value = Value::Array(objects);

    // Custom formatting with specified indent
    let indent_str = " ".repeat(indent as usize);
    let mut buf = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(
        &mut buf,
        serde_json::ser::PrettyFormatter::with_indent(indent_str.as_bytes()),
    );
    value
        .serialize(&mut serializer)
        .map_err(|e| e.to_string())?;

    String::from_utf8(buf).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate_csv;

    const NOT_AN_ARRAY: &str = r#"JSON must be an array of objects (e.g., [{"name": "Alice"}])"#;
    const NOT_OBJECTS: &str = r#"All array items must be objects (e.g., [{"name": "Alice"}])"#;

    #[test]
    fn json_to_csv_simple() {
        let result = json_to_csv(r#"[{"name":"Alice","age":30},{"name":"Bob","age":25}]"#).unwrap();
        assert_eq!(result, "age,name\n30,Alice\n25,Bob");
    }

    #[test]
    fn json_to_csv_nested() {
        let result = json_to_csv(r#"[{"user":{"name":"Alice","city":"NYC"}}]"#).unwrap();
        assert_eq!(result, "user.city,user.name\nNYC,Alice");
    }

    #[test]
    fn json_to_csv_commas_in_values() {
        let result = json_to_csv(r#"[{"name":"Smith, Jr.","age":40}]"#).unwrap();
        assert_eq!(result, "age,name\n40,\"Smith, Jr.\"");
    }

    #[test]
    fn json_to_csv_escape_double_quotes() {
        let result = json_to_csv(r#"[{"quote":"He said \"hello\""}]"#).unwrap();
        assert_eq!(result, "quote\n\"He said \"\"hello\"\"\"");
    }

    #[test]
    fn json_to_csv_newlines_in_values() {
        let result = json_to_csv("[{\"text\":\"line1\\nline2\"}]").unwrap();
        assert_eq!(result, "text\n\"line1\nline2\"");
    }

    #[test]
    fn json_to_csv_carriage_return_in_values() {
        let result = json_to_csv("[{\"text\":\"a\\rb\"}]").unwrap();
        assert_eq!(result, "text\n\"a\rb\"");
    }

    #[test]
    fn json_to_csv_escapes_headers() {
        let result = json_to_csv(r#"[{"a,b":1,"c\"d":2}]"#).unwrap();
        assert_eq!(result, "\"a,b\",\"c\"\"d\"\n1,2");
    }

    #[test]
    fn json_to_csv_unicode() {
        let result = json_to_csv(r#"[{"emoji":"🎉","cjk":"日本語"}]"#).unwrap();
        assert_eq!(result, "cjk,emoji\n日本語,🎉");
    }

    #[test]
    fn json_to_csv_empty_array() {
        assert_eq!(
            json_to_csv("[]").unwrap_err(),
            r#"JSON array must contain at least one object (e.g., [{"name": "Alice"}])"#
        );
    }

    #[test]
    fn json_to_csv_single_item() {
        assert_eq!(json_to_csv(r#"[{"a":1}]"#).unwrap(), "a\n1");
    }

    #[test]
    fn json_to_csv_objects_with_no_keys() {
        assert_eq!(json_to_csv("[{},{}]").unwrap(), "\n\n");
        assert_eq!(json_to_csv(r#"[{"a":{}},{"b":1}]"#).unwrap(), "b\n\n1");
    }

    #[test]
    fn json_to_csv_different_keys() {
        let result = json_to_csv(r#"[{"a":1,"b":2},{"b":3,"c":4}]"#).unwrap();
        assert_eq!(result, "a,b,c\n1,2,\n,3,4");
    }

    #[test]
    fn json_to_csv_sorts_keys_at_every_depth() {
        let result = json_to_csv(r#"[{"z":{"b":1,"a":2},"B":3,"a":4}]"#).unwrap();
        assert_eq!(result, "B,a,z.a,z.b\n3,4,2,1");
    }

    #[test]
    fn json_to_csv_empty_key_adds_no_prefix() {
        let result = json_to_csv(r#"[{"":{"a":1},"b":{"":2}}]"#).unwrap();
        assert_eq!(result, "a,b.\n1,2");
    }

    #[test]
    fn json_to_csv_empty_input() {
        assert_eq!(json_to_csv("").unwrap_err(), "Empty input");
    }

    #[test]
    fn json_to_csv_whitespace_input() {
        assert_eq!(json_to_csv("   ").unwrap_err(), "Empty input");
    }

    #[test]
    fn json_to_csv_non_array_object() {
        assert_eq!(json_to_csv(r#"{"a":1}"#).unwrap_err(), NOT_AN_ARRAY);
    }

    #[test]
    fn json_to_csv_non_array_string() {
        assert_eq!(json_to_csv(r#""hello""#).unwrap_err(), NOT_AN_ARRAY);
    }

    #[test]
    fn json_to_csv_array_of_non_objects() {
        assert_eq!(json_to_csv("[1,2,3]").unwrap_err(), NOT_OBJECTS);
        assert_eq!(json_to_csv(r#"[{"a":1},null]"#).unwrap_err(), NOT_OBJECTS);
    }

    #[test]
    fn json_to_csv_deeply_nested() {
        let result = json_to_csv(r#"[{"a":{"b":{"c":"deep"}}}]"#).unwrap();
        assert_eq!(result, "a.b.c\ndeep");
    }

    #[test]
    fn json_to_csv_mid_field_quotes() {
        let result = json_to_csv(r#"[{"note":"foo\"bar"}]"#).unwrap();
        assert_eq!(result, "note\n\"foo\"\"bar\"");
    }

    #[test]
    fn json_to_csv_invalid_json() {
        assert_eq!(
            json_to_csv("{invalid}").unwrap_err(),
            "key must be a string at line 1 column 2"
        );
    }

    #[test]
    fn json_to_csv_array_values() {
        let result = json_to_csv(r#"[{"tags":["dev","tools"]}]"#).unwrap();
        // Array is JSON-stringified then CSV-escaped (quotes doubled, wrapped in quotes)
        assert_eq!(result, "tags\n\"[\"\"dev\"\",\"\"tools\"\"]\"");
    }

    // Inside an array, objects keep their key order and are not flattened.
    #[test]
    fn json_to_csv_array_values_are_compact_json() {
        let result = json_to_csv(r#"[{"a":[ {"z":null, "b":[]}, 1.5, "\n" ]}]"#).unwrap();
        assert_eq!(
            result,
            "a\n\"[{\"\"z\"\":null,\"\"b\"\":[]},1.5,\"\"\\n\"\"]\""
        );
    }

    #[test]
    fn json_to_csv_null_and_boolean() {
        let result = json_to_csv(r#"[{"active":true,"deleted":false,"note":null}]"#).unwrap();
        assert_eq!(result, "active,deleted,note\ntrue,false,null");
    }

    #[test]
    fn json_to_csv_large_dataset() {
        let items: Vec<String> = (0..100)
            .map(|i| format!(r#"{{"id":{i},"name":"user{i}"}}"#))
            .collect();
        let rows: Vec<String> = (0..100).map(|i| format!("{i},user{i}")).collect();
        let result = json_to_csv(&format!("[{}]", items.join(","))).unwrap();
        assert_eq!(result, format!("id,name\n{}", rows.join("\n")));
    }

    #[test]
    fn csv_to_json_simple() {
        assert_eq!(
            csv_to_json("name,age\nAlice,30\nBob,25", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"age\": \"30\"\n  },\n  {\n    \"name\": \"Bob\",\n    \"age\": \"25\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_quoted_commas() {
        assert_eq!(
            csv_to_json("name,title\nAlice,\"CTO, Inc\"", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"title\": \"CTO, Inc\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_quoted_newlines() {
        assert_eq!(
            csv_to_json("name,bio\nAlice,\"line1\nline2\"", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"bio\": \"line1\\nline2\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_escaped_quotes() {
        assert_eq!(
            csv_to_json("name,quote\nAlice,\"He said \"\"hello\"\"\"", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"quote\": \"He said \\\"hello\\\"\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_crlf() {
        assert_eq!(
            csv_to_json("name,age\r\nAlice,30\r\nBob,25", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"age\": \"30\"\n  },\n  {\n    \"name\": \"Bob\",\n    \"age\": \"25\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_trailing_newline() {
        assert_eq!(
            csv_to_json("name\nAlice\n", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_empty_fields() {
        assert_eq!(
            csv_to_json("a,b,c\n1,,3", 2).unwrap(),
            "[\n  {\n    \"a\": \"1\",\n    \"b\": \"\",\n    \"c\": \"3\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_fills_short_rows_and_cuts_long_ones() {
        assert_eq!(
            csv_to_json("a,b\n1\n2,3,4", 0).unwrap(),
            "[\n{\n\"a\": \"1\",\n\"b\": \"\"\n},\n{\n\"a\": \"2\",\n\"b\": \"3\"\n}\n]"
        );
    }

    #[test]
    fn csv_to_json_header_only() {
        assert_eq!(csv_to_json("name,age", 2).unwrap(), "[]");
    }

    #[test]
    fn csv_to_json_empty_input() {
        assert_eq!(csv_to_json("", 2).unwrap_err(), "Empty input");
    }

    #[test]
    fn csv_to_json_whitespace_input() {
        assert_eq!(csv_to_json("   ", 2).unwrap_err(), "Empty input");
        assert_eq!(csv_to_json("\n\r\n", 2).unwrap_err(), "Empty input");
    }

    // Not blank, but it parses to no rows.
    #[test]
    fn csv_to_json_one_empty_quoted_field_is_empty_input() {
        assert_eq!(csv_to_json("\"\"", 2).unwrap_err(), "Empty input");
    }

    #[test]
    fn csv_to_json_custom_indent() {
        assert_eq!(
            csv_to_json("a\n1", 4).unwrap(),
            "[\n    {\n        \"a\": \"1\"\n    }\n]"
        );
    }

    #[test]
    fn csv_to_json_mid_field_quotes() {
        assert_eq!(
            csv_to_json("name\nfoo\"bar", 2).unwrap(),
            "[\n  {\n    \"name\": \"foo\\\"bar\"\n  }\n]"
        );
    }

    #[test]
    fn csv_to_json_preserves_header_order() {
        assert_eq!(
            csv_to_json("name,age\nAlice,30", 2).unwrap(),
            "[\n  {\n    \"name\": \"Alice\",\n    \"age\": \"30\"\n  }\n]"
        );
    }

    #[test]
    fn round_trip_json_csv_json() {
        let original = r#"[{"name":"Alice","age":"30"},{"name":"Bob","age":"25"}]"#;
        let csv = json_to_csv(original).unwrap();
        assert_eq!(validate_csv(&csv), None);
        let round_tripped = csv_to_json(&csv, 2).unwrap();
        let orig_val: Value = serde_json::from_str(original).unwrap();
        let rt_val: Value = serde_json::from_str(&round_tripped).unwrap();
        assert_eq!(orig_val, rt_val);
    }

    // ── data-loss regressions (#313) ──

    #[test]
    fn csv_to_json_unterminated_quote_is_an_error() {
        let err = csv_to_json("a\n\"b", 2).unwrap_err();
        assert_eq!(err, "Unterminated quoted field");
    }

    #[test]
    fn csv_to_json_unterminated_quote_in_header_is_an_error() {
        let err = csv_to_json("\"a,b\n1,2", 2).unwrap_err();
        assert_eq!(err, "Unterminated quoted field");
    }

    #[test]
    fn csv_to_json_terminated_quote_at_eof_still_converts() {
        let result = csv_to_json("a\n\"b\"", 2).unwrap();
        let parsed: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed[0]["a"], "b");
    }

    #[test]
    fn json_to_csv_colliding_flattened_keys_is_an_error() {
        let err = json_to_csv(r#"[{"a.b":1,"a":{"b":2}}]"#).unwrap_err();
        assert_eq!(
            err,
            "Key \"a.b\" is produced by more than one path in the same object, so one value would be lost. Rename one of the keys."
        );
    }

    #[test]
    fn json_to_csv_colliding_keys_in_a_later_row_is_an_error() {
        let err = json_to_csv(r#"[{"x":1},{"a.b":1,"a":{"b":2}}]"#).unwrap_err();
        assert!(err.contains("\"a.b\""));
    }

    #[test]
    fn json_to_csv_same_dotted_key_in_different_rows_is_fine() {
        let result = json_to_csv(r#"[{"a.b":1},{"a":{"b":2}}]"#).unwrap();
        assert_eq!(result, "a.b\n1\n2");
    }

    #[test]
    fn csv_to_json_duplicate_headers_is_an_error() {
        let err = csv_to_json("a,a\n1,2", 2).unwrap_err();
        assert_eq!(
            err,
            "Duplicate CSV header \"a\": columns with the same name cannot all be kept. Rename one of them."
        );
    }

    #[test]
    fn csv_to_json_duplicate_headers_with_no_rows_is_an_error() {
        assert!(csv_to_json("a,b,a", 2).is_err());
    }

    #[test]
    fn csv_to_json_duplicate_empty_headers_is_an_error() {
        assert!(csv_to_json(",\n1,2", 2).is_err());
    }

    #[test]
    fn round_trip_csv_json_csv() {
        let original = "age,name\n30,Alice\n25,Bob";
        let json = csv_to_json(original, 2).unwrap();
        assert_eq!(json_to_csv(&json).unwrap(), original);
    }
}
