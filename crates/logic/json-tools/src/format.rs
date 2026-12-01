//! Pretty-printing with a chosen indent, and the parse-error message.

use serde_json::Value;

pub fn format_json(input: &str, indent: u32) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }

    let value: Value = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;

    let indent_str = " ".repeat(indent as usize);
    let formatter = serde_json::ser::PrettyFormatter::with_indent(indent_str.as_bytes());
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    serde::Serialize::serialize(&value, &mut ser).map_err(|e| e.to_string())?;
    String::from_utf8(buf).map_err(|e| e.to_string())
}

pub fn get_json_parse_error(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some("Empty input".into());
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(_) => None,
        Err(e) => Some(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_ERROR: &str = "key must be a string at line 1 column 2";
    const NESTED: &str = r#"{"a":{"b":[1,{}],"c":[]},"d":null}"#;

    #[test]
    fn format_simple() {
        assert_eq!(
            format_json(r#"{"name":"John","age":30}"#, 2).unwrap(),
            "{\n  \"name\": \"John\",\n  \"age\": 30\n}"
        );
    }

    #[test]
    fn format_array() {
        assert_eq!(format_json("[1,2,3]", 2).unwrap(), "[\n  1,\n  2,\n  3\n]");
    }

    #[test]
    fn format_keeps_the_key_order() {
        assert_eq!(
            format_json(r#"{"z":1,"a":2}"#, 2).unwrap(),
            "{\n  \"z\": 1,\n  \"a\": 2\n}"
        );
    }

    #[test]
    fn format_nested_at_each_depth() {
        assert_eq!(
            format_json(NESTED, 3).unwrap(),
            "{\n   \"a\": {\n      \"b\": [\n         1,\n         {}\n      ],\n      \"c\": []\n   },\n   \"d\": null\n}"
        );
    }

    #[test]
    fn custom_indent() {
        assert_eq!(format_json(r#"{"a":1}"#, 4).unwrap(), "{\n    \"a\": 1\n}");
        assert_eq!(format_json("[[1]]", 1).unwrap(), "[\n [\n  1\n ]\n]");
    }

    #[test]
    fn zero_indent_still_breaks_lines() {
        assert_eq!(
            format_json(NESTED, 0).unwrap(),
            "{\n\"a\": {\n\"b\": [\n1,\n{}\n],\n\"c\": []\n},\n\"d\": null\n}"
        );
    }

    #[test]
    fn format_leaves_spaces_and_escapes_inside_strings() {
        assert_eq!(
            format_json(r#"["  a\n    b\r\t  ", {"  k": "    "}]"#, 4).unwrap(),
            "[\n    \"  a\\n    b\\r\\t  \",\n    {\n        \"  k\": \"    \"\n    }\n]"
        );
    }

    #[test]
    fn format_trims_and_passes_a_scalar_through() {
        assert_eq!(format_json("\u{a0}\n 42 \t", 2).unwrap(), "42");
    }

    #[test]
    fn format_is_idempotent_on_formatted_json() {
        let formatted = "{\n  \"name\": \"John\"\n}";
        assert_eq!(format_json(formatted, 2).unwrap(), formatted);
    }

    #[test]
    fn format_passes_each_scalar_through() {
        for scalar in [r#""hello""#, "42", "true", "null"] {
            assert_eq!(format_json(scalar, 2).unwrap(), scalar);
        }
    }

    #[test]
    fn format_keeps_escapes_and_unicode_content() {
        let escaped = format_json(r#"{"msg":"hello\nworld","quote":"\"hi\""}"#, 2).unwrap();
        assert!(escaped.contains(r#""hello\nworld""#), "{escaped}");
        assert!(escaped.contains(r#""\"hi\"""#), "{escaped}");
        let unicode = format_json(r#"{"emoji":"🎉","cjk":"日本語"}"#, 2).unwrap();
        assert!(
            unicode.contains("🎉") && unicode.contains("日本語"),
            "{unicode}"
        );
    }

    #[test]
    fn format_a_large_object_a_line_a_key() {
        let keys: Vec<String> = (0..100).map(|i| format!("\"key{i}\":{i}")).collect();
        let formatted = format_json(&format!("{{{}}}", keys.join(",")), 2).unwrap();
        assert_eq!(formatted.lines().count(), 102);
    }

    #[test]
    fn empty_input() {
        assert_eq!(format_json("", 2).unwrap_err(), "Empty input");
        assert_eq!(format_json(" \n ", 2).unwrap_err(), "Empty input");
    }

    #[test]
    fn invalid_json() {
        assert_eq!(format_json("{invalid}", 2).unwrap_err(), KEY_ERROR);
    }

    #[test]
    fn parse_error_valid() {
        assert_eq!(get_json_parse_error(r#" {"key":"value"} "#), None);
    }

    #[test]
    fn parse_error_empty() {
        assert_eq!(get_json_parse_error("  ").unwrap(), "Empty input");
    }

    #[test]
    fn parse_error_invalid() {
        assert_eq!(get_json_parse_error("  {invalid}").unwrap(), KEY_ERROR);
    }
}
