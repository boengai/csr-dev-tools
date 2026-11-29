//! Sorting object keys and array items at every depth, to compare two documents.

use serde_json::Value;

pub fn deep_sort_json(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string(&sort_value(&value)).map_err(|e| e.to_string())
}

pub fn get_json_diff_error(input: &str, label: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(_) => None,
        Err(e) => Some(format!("{label} JSON is invalid: {e}")),
    }
}

fn sort_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted: serde_json::Map<String, Value> = serde_json::Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                sorted.insert(key.clone(), sort_value(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(arr) => {
            let mut sorted: Vec<Value> = arr.iter().map(sort_value).collect();
            sorted.sort_by(|a, b| {
                let a_str = serde_json::to_string(a).unwrap_or_default();
                let b_str = serde_json::to_string(b).unwrap_or_default();
                a_str.cmp(&b_str)
            });
            Value::Array(sorted)
        }
        _ => value.clone(),
    }
}

pub fn normalize_json(input: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let sorted = sort_value(&parsed);
    serde_json::to_string_pretty(&sorted).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_ERROR: &str = "key must be a string at line 1 column 2";

    #[test]
    fn sort_object_keys() {
        assert_eq!(
            deep_sort_json(r#"{"z": 1, "a": 2, "m": 3}"#).unwrap(),
            r#"{"a":2,"m":3,"z":1}"#
        );
    }

    #[test]
    fn sort_nested_object_keys() {
        assert_eq!(
            deep_sort_json(r#"{"b":{"z":1,"a":2},"a":{"y":3,"x":4}}"#).unwrap(),
            r#"{"a":{"x":4,"y":3},"b":{"a":2,"z":1}}"#
        );
    }

    #[test]
    fn sort_array() {
        assert_eq!(deep_sort_json("[3,1,2]").unwrap(), "[1,2,3]");
        assert_eq!(
            deep_sort_json(r#"["c","a","b"]"#).unwrap(),
            r#"["a","b","c"]"#
        );
    }

    #[test]
    fn sort_array_by_json_text_not_by_value() {
        assert_eq!(deep_sort_json("[9,10,1]").unwrap(), "[1,10,9]");
        assert_eq!(
            deep_sort_json(r#"[{"z":1},"hello",42,{"a":2}]"#).unwrap(),
            r#"["hello",42,{"a":2},{"z":1}]"#
        );
    }

    #[test]
    fn sort_array_items_by_their_sorted_text() {
        assert_eq!(
            deep_sort_json(r#"[{"b":1,"a":9},{"a":2}]"#).unwrap(),
            r#"[{"a":2},{"a":9,"b":1}]"#
        );
    }

    #[test]
    fn primitives_pass_through() {
        for input in ["null", "true", "42", r#""hello""#, "{}", "[]"] {
            assert_eq!(deep_sort_json(input).unwrap(), input);
        }
    }

    #[test]
    fn deep_sort_reports_the_parse_error() {
        assert_eq!(deep_sort_json("{invalid}").unwrap_err(), KEY_ERROR);
        assert_eq!(
            deep_sort_json("").unwrap_err(),
            "EOF while parsing a value at line 1 column 0"
        );
    }

    #[test]
    fn normalize_sorts_and_indents_by_two() {
        assert_eq!(
            normalize_json(r#"{"z":[{"d":1,"c":2}],"a":2}"#).unwrap(),
            "{\n  \"a\": 2,\n  \"z\": [\n    {\n      \"c\": 2,\n      \"d\": 1\n    }\n  ]\n}"
        );
    }

    #[test]
    fn normalize_different_key_order() {
        let expected = "{\n  \"a\": 2,\n  \"z\": 1\n}";
        assert_eq!(normalize_json(r#"{"z":1,"a":2}"#).unwrap(), expected);
        assert_eq!(normalize_json(r#"{"a":2,"z":1}"#).unwrap(), expected);
    }

    #[test]
    fn normalize_reports_the_parse_error() {
        assert_eq!(normalize_json("{invalid}").unwrap_err(), KEY_ERROR);
    }

    #[test]
    fn diff_error_is_absent_for_valid_or_blank_input() {
        for input in [r#"{"key":"value"}"#, " [1] ", "", "   "] {
            assert_eq!(get_json_diff_error(input, "Original"), None);
        }
    }

    #[test]
    fn diff_error_names_the_side() {
        assert_eq!(
            get_json_diff_error("  {invalid}", "Original").unwrap(),
            "Original JSON is invalid: key must be a string at line 1 column 2"
        );
    }
}
