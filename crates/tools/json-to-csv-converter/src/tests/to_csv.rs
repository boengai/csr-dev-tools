//! `jsonToCsv` in `src/utils/csv.spec.ts`: each case is named for the one it holds.

use super::*;
use crate::tests::{SHAPE, to_csv};

#[test]
fn simple_array_of_flat_objects() {
    assert_eq!(
        to_csv("[{\"name\":\"Alice\",\"age\":30},{\"name\":\"Bob\",\"age\":25}]"),
        "age,name\n30,Alice\n25,Bob"
    );
}

#[test]
fn nested_objects_flatten_with_dot_notation_headers() {
    let csv = to_csv("[{\"user\":{\"name\":\"Alice\",\"city\":\"NYC\"}}]");
    assert!(csv.contains("user.city,user.name"));
    assert!(csv.contains("NYC,Alice"));
}

#[test]
fn values_with_commas_are_quoted() {
    assert!(to_csv("[{\"name\":\"Smith, Jr.\",\"age\":40}]").contains("\"Smith, Jr.\""));
}

#[test]
fn double_quotes_in_values_are_escaped() {
    assert!(
        to_csv("[{\"quote\":\"He said \\\"hello\\\"\"}]").contains("\"He said \"\"hello\"\"\"")
    );
}

#[test]
fn values_with_newlines_are_quoted() {
    assert!(to_csv("[{\"text\":\"line1\\nline2\"}]").contains("\"line1\nline2\""));
}

#[test]
fn unicode_content_is_kept() {
    let csv = to_csv("[{\"emoji\":\"🎉\",\"cjk\":\"日本語\"}]");
    assert!(csv.contains('🎉'));
    assert!(csv.contains("日本語"));
}

#[test]
fn an_empty_array_asks_for_an_object() {
    assert_eq!(
        json_to_csv_text("[]").unwrap_err(),
        format!("JSON array must contain at least one object {SHAPE}")
    );
}

#[test]
fn a_single_item_array_is_a_header_and_a_row() {
    assert_eq!(to_csv("[{\"a\":1}]"), "a\n1");
}

#[test]
fn objects_with_different_keys_take_the_union_of_them() {
    assert_eq!(
        to_csv("[{\"a\":1,\"b\":2},{\"b\":3,\"c\":4}]"),
        "a,b,c\n1,2,\n,3,4"
    );
}

/// The shell never converts a blank source (`isEmpty`), but the conversion's
/// own answer to one is `Empty input`, and so is the narrated one.
#[test]
fn an_empty_or_blank_source_is_empty_input() {
    for source in ["", "   "] {
        assert_eq!(
            json_to_csv(source).unwrap_err(),
            "Empty input",
            "{source:?}"
        );
        assert_eq!(
            json_to_csv_text(source).unwrap_err(),
            "Invalid JSON: Empty input",
            "{source:?}"
        );
        assert_eq!(csv_to_json(source, INDENT).unwrap_err(), "Empty input");
        assert_eq!(
            csv_to_json_text(source).unwrap_err(),
            "Invalid CSV: Empty input"
        );
    }
}

#[test]
fn json_that_is_not_an_array_asks_for_an_array_of_objects() {
    for source in ["{\"a\":1}", "\"hello\""] {
        assert_eq!(
            json_to_csv_text(source).unwrap_err(),
            format!("JSON must be an array of objects {SHAPE}"),
            "{source}"
        );
    }
}

#[test]
fn an_array_of_non_objects_asks_for_objects() {
    assert_eq!(
        json_to_csv_text("[1,2,3]").unwrap_err(),
        format!("All array items must be objects {SHAPE}")
    );
}

#[test]
fn deeply_nested_objects_flatten_with_dot_notation() {
    assert_eq!(to_csv("[{\"a\":{\"b\":{\"c\":\"deep\"}}}]"), "a.b.c\ndeep");
}

#[test]
fn a_quote_in_the_middle_of_a_value_is_escaped() {
    assert!(to_csv("[{\"note\":\"foo\\\"bar\"}]").contains("\"foo\"\"bar\""));
}

/// `main`'s message for JSON that does not parse is the narrated one.
#[test]
fn invalid_json_is_narrated() {
    assert_eq!(
        json_to_csv_text("{invalid}").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
    assert_eq!(
        json_to_csv_text("[{\"a\":1},]").unwrap_err(),
        "Invalid JSON: trailing comma at line 1 column 10"
    );
}

#[test]
fn array_values_in_cells_are_json_text() {
    let csv = to_csv("[{\"tags\":[\"dev\",\"tools\"]}]");
    assert_eq!(csv, "tags\n\"[\"\"dev\"\",\"\"tools\"\"]\"");
}

#[test]
fn null_and_boolean_values_are_written_as_words() {
    let csv = to_csv("[{\"active\":true,\"deleted\":false,\"note\":null}]");
    assert_eq!(csv, "active,deleted,note\ntrue,false,null");
}

/// `should throw when two paths flatten to the same key instead of dropping a
/// value`. The shape of the JSON is not a parse error, so the message flows
/// through as it is.
#[test]
fn two_paths_to_one_key_are_refused() {
    let error = json_to_csv_text("[{\"a.b\":1,\"a\":{\"b\":2}}]").unwrap_err();
    assert!(
        error.starts_with("Key \"a.b\" is produced by more than one path"),
        "{error}"
    );
    assert!(!error.starts_with("Invalid"));
}

#[test]
fn a_large_dataset_is_a_header_and_a_row_each() {
    let items: Vec<_> = (0..100)
        .map(|i| format!("{{\"id\":{i},\"name\":\"user{i}\"}}"))
        .collect();
    let csv = to_csv(&format!("[{}]", items.join(",")));
    assert_eq!(csv.split('\n').count(), 101);
}
