//! `JSON.stringify(value, null, 2)`, as Node writes each of these.

use serde_json::Value;

use crate::stringify::{MAX_OUTPUT_BYTES, stringify, write};

fn written(text: &str) -> String {
    stringify(&serde_json::from_str::<Value>(text).unwrap()).unwrap()
}

#[test]
fn scalars_are_written_as_they_are() {
    for (text, wanted) in [
        ("null", "null"),
        ("true", "true"),
        ("false", "false"),
        ("1.0", "1"),
        ("-0", "0"),
        ("1e2", "100"),
        ("1E+21", "1e+21"),
        ("12345678901234567890", "12345678901234567000"),
        (r#""a""#, r#""a""#),
    ] {
        assert_eq!(written(text), wanted, "{text}");
    }
}

#[test]
fn empty_containers_are_one_token() {
    assert_eq!(written("[]"), "[]");
    assert_eq!(written("{}"), "{}");
    assert_eq!(
        written(r#"{"a":[],"b":{}}"#),
        "{\n  \"a\": [],\n  \"b\": {}\n}"
    );
}

#[test]
fn containers_are_indented_two_spaces_a_level() {
    assert_eq!(
        written(r#"{"a":[1,{"b":null}],"c":"d"}"#),
        "{\n  \"a\": [\n    1,\n    {\n      \"b\": null\n    }\n  ],\n  \"c\": \"d\"\n}"
    );
    assert_eq!(written("[[1]]"), "[\n  [\n    1\n  ]\n]");
}

/// A JavaScript object lists the keys that are array indices first, lowest
/// first, and the rest as they were written.
#[test]
fn index_keys_come_first_in_order() {
    assert_eq!(
        written(
            r#"{"b":0,"10":1,"a":2,"9":3,"01":4,"-1":5,"4294967295":6,"4294967294":7,"":8,"0":9}"#
        ),
        "{\n  \"0\": 9,\n  \"9\": 3,\n  \"10\": 1,\n  \"4294967294\": 7,\n  \"b\": 0,\n  \"a\": 2,\n  \"01\": 4,\n  \"-1\": 5,\n  \"4294967295\": 6,\n  \"\": 8\n}"
    );
}

/// A key written twice keeps its first place and its last value.
#[test]
fn a_repeated_key_keeps_its_place_and_its_last_value() {
    assert_eq!(
        written(r#"{"a":1,"b":2,"a":3}"#),
        "{\n  \"a\": 3,\n  \"b\": 2\n}"
    );
}

#[test]
fn strings_are_escaped_as_json_stringify_escapes_them() {
    assert_eq!(
        written(r#""\"\\\/\b\f\n\r\t\u0000\u001f\u007f é😀""#),
        "\"\\\"\\\\/\\b\\f\\n\\r\\t\\u0000\\u001f\u{7f}\u{2028}é😀\""
    );
    assert_eq!(written(r#"{"a\nb":"c"}"#), "{\n  \"a\\nb\": \"c\"\n}");
}

/// Wide at the depth limit the indent outgrows the document: past the limit
/// there is no text.
#[test]
fn text_past_the_limit_is_refused_and_text_at_it_is_not() {
    let deep = |items: usize| {
        let inner = vec!["1"; items].join(",");
        serde_json::from_str::<Value>(&format!("{}{inner}{}", "[".repeat(100), "]".repeat(100)))
            .unwrap()
    };
    assert!(stringify(&deep(10)).is_some());
    assert!(stringify(&deep(300_000)).is_none());
    let flat = Value::Array(vec![Value::Bool(true); MAX_OUTPUT_BYTES / 10]);
    assert!(stringify(&flat).is_some());
}

/// The closing line is written after the last check, so it is counted too.
#[test]
fn the_closing_lines_count_toward_the_limit() {
    // Each item is eight bytes with its comma, so this much is the limit before
    // the closing newline and bracket.
    let items = MAX_OUTPUT_BYTES / 8;
    assert!(stringify(&Value::Array(vec![Value::Bool(true); items - 1])).is_some());
    assert!(stringify(&Value::Array(vec![Value::Bool(true); items])).is_none());
}

/// The text stops growing at the first line that starts past the limit, rather
/// than being written out whole and refused after.
#[test]
fn writing_stops_at_the_first_line_past_the_limit() {
    let mut out = String::new();
    let items = Value::Array(vec![Value::Bool(true); MAX_OUTPUT_BYTES / 8 + 1000]);
    assert!(write(&items, 0, &mut out).is_none());
    // Each item is eight bytes with its comma: this is the first line check
    // that sees more than the limit.
    assert_eq!(out.len(), MAX_OUTPUT_BYTES + 1);
}

/// A line that starts exactly at the limit is still written.
#[test]
fn a_line_that_starts_at_the_limit_is_written() {
    let long = "x".repeat(MAX_OUTPUT_BYTES - 7);
    let items = Value::Array(vec![
        Value::String(long),
        Value::Bool(true),
        Value::Bool(true),
    ]);
    let mut out = String::new();
    assert!(write(&items, 0, &mut out).is_none());
    // The check before the second item sees the limit itself; the one before
    // the third sees seven bytes more and one comma.
    assert_eq!(out.len(), MAX_OUTPUT_BYTES + 8);
}
