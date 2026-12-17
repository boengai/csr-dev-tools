//! `csvToJson` in `src/utils/csv.spec.ts`: each case is named for the one it holds.

use super::*;
use crate::tests::{rows, to_json};

#[test]
fn simple_csv_is_an_array_of_objects() {
    let parsed = rows("name,age\nAlice,30\nBob,25");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0], serde_json::json!({"name": "Alice", "age": "30"}));
}

#[test]
fn quoted_fields_hold_commas() {
    assert_eq!(
        rows("name,title\nAlice,\"CTO, Inc\"")[0]["title"],
        "CTO, Inc"
    );
}

#[test]
fn quoted_fields_hold_newlines() {
    assert_eq!(
        rows("name,bio\nAlice,\"line1\nline2\"")[0]["bio"],
        "line1\nline2"
    );
}

#[test]
fn doubled_quotes_in_a_quoted_field_are_one_quote() {
    assert_eq!(
        rows("name,quote\nAlice,\"He said \"\"hello\"\"\"")[0]["quote"],
        "He said \"hello\""
    );
}

#[test]
fn crlf_line_endings_end_rows() {
    assert_eq!(rows("name,age\r\nAlice,30\r\nBob,25").len(), 2);
}

#[test]
fn a_trailing_newline_makes_no_empty_row() {
    assert_eq!(rows("name\nAlice\n").len(), 1);
}

#[test]
fn empty_fields_are_empty_strings() {
    assert_eq!(
        rows("a,b,c\n1,,3")[0],
        serde_json::json!({"a": "1", "b": "", "c": "3"})
    );
}

#[test]
fn header_only_csv_is_an_empty_array() {
    assert_eq!(rows("name,age").len(), 0);
    assert_eq!(to_json("name,age"), "[]");
}

/// `should support custom indent`: the Tool has no control for it, so it is
/// two spaces, as `main` calls `csvToJson` with its default.
#[test]
fn the_json_is_indented_by_two_spaces() {
    assert!(to_json("a\n1").contains("    \"a\""));
    assert_eq!(to_json("a\n1"), "[\n  {\n    \"a\": \"1\"\n  }\n]");
}

/// `should throw on an unterminated quoted field instead of converting it`,
/// narrated by the shell as a parse error of the CSV.
#[test]
fn an_unterminated_quoted_field_is_refused() {
    assert_eq!(
        csv_to_json_text("a\n\"b").unwrap_err(),
        "Invalid CSV: Unterminated quoted field"
    );
}

/// `should throw on duplicate headers instead of dropping the earlier column`:
/// the CSV is valid, so the message flows through as it is.
#[test]
fn a_repeated_header_is_refused() {
    let error = csv_to_json_text("a,a\n1,2").unwrap_err();
    assert!(error.starts_with("Duplicate CSV header \"a\""), "{error}");
    assert!(!error.starts_with("Invalid"));
}

#[test]
fn a_quote_in_the_middle_of_a_field_is_a_literal() {
    assert_eq!(rows("name\nfoo\"bar")[0]["name"], "foo\"bar");
}
