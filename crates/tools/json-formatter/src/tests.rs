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
