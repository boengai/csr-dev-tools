//! What `main`'s `JsonFormatter.tsx` and its journeys do with the source.

use super::*;

#[test]
fn the_source_is_indented_two_spaces() {
    assert_eq!(
        format(r#"{"name":"John","age":30,"tags":["dev","tools"]}"#).unwrap(),
        "{\n  \"name\": \"John\",\n  \"age\": 30,\n  \"tags\": [\n    \"dev\",\n    \"tools\"\n  ]\n}"
    );
}

/// The journeys' input and its output.
#[test]
fn the_journeys_input_formats() {
    assert_eq!(format(r#"{"a":1}"#).unwrap(), "{\n  \"a\": 1\n}");
}

#[test]
fn the_keys_stay_in_the_order_they_came() {
    assert_eq!(
        format(r#"{"z":1,"a":2}"#).unwrap(),
        "{\n  \"z\": 1,\n  \"a\": 2\n}"
    );
}

/// `main` formats the text trimmed, so a scalar passes through.
#[test]
fn whitespace_around_the_source_is_dropped() {
    assert_eq!(format(" \n 42 \t").unwrap(), "42");
}

#[test]
fn a_formatted_source_formats_to_itself() {
    let formatted = format(r#"{"a":{"b":[1,2]}}"#).unwrap();
    assert_eq!(format(&formatted).unwrap(), formatted);
}

/// The journey's half-typed source: the reason is named for the format.
#[test]
fn a_source_that_is_not_json_says_why() {
    assert_eq!(
        format(r#"{"a":"#).unwrap_err(),
        "Invalid JSON: EOF while parsing a value at line 1 column 5"
    );
    assert_eq!(
        format("{invalid}").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}

#[test]
fn a_text_after_the_value_is_not_json() {
    assert_eq!(
        format("1 2").unwrap_err(),
        "Invalid JSON: trailing characters at line 1 column 3"
    );
}

/// `json.spec.ts` › "should handle primitive values".
#[test]
fn a_scalar_formats_to_itself() {
    for scalar in [r#""hello""#, "42", "true", "null"] {
        assert_eq!(format(scalar).unwrap(), scalar);
    }
}

/// `json.spec.ts` › "should handle special characters in strings": the
/// escapes stay escapes, and a character that needs none stays itself.
#[test]
fn escapes_and_unicode_inside_strings_are_kept() {
    let formatted = format(r#"{"msg":"hello\nworld","quote":"\"hi\""}"#).unwrap();
    assert!(formatted.contains(r#""hello\nworld""#), "{formatted}");
    assert!(formatted.contains(r#""\"hi\"""#), "{formatted}");
    let formatted = format(r#"{"emoji":"🎉","cjk":"日本語"}"#).unwrap();
    assert!(
        formatted.contains('🎉') && formatted.contains("日本語"),
        "{formatted}"
    );
}

#[test]
fn nested_objects_indent_each_level() {
    assert!(
        format(r#"{"a":{"b":{"c":1}}}"#)
            .unwrap()
            .contains("      \"c\": 1")
    );
}

/// `json.spec.ts` › "should handle large JSON objects": a hundred keys are
/// a hundred lines between the braces.
#[test]
fn a_large_object_has_a_line_a_key() {
    let keys: Vec<String> = (0..100).map(|i| format!("\"key{i}\":{i}")).collect();
    let formatted = format(&format!("{{{}}}", keys.join(","))).unwrap();
    assert_eq!(formatted.lines().count(), 102);
}

/// The shell never runs `compute` on a blank source; if it did, the reason
/// would be the parse error's.
#[test]
fn a_blank_source_is_an_empty_input_error() {
    assert_eq!(format("  ").unwrap_err(), "Invalid JSON: Empty input");
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(JsonFormatterEntry(()).into_element().is_ok());
}
