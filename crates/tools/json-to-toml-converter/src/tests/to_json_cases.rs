//! TOML read as JSON: what `main`'s `parsers` package answers for each form.

use super::to_json;

#[test]
fn tables_nest_and_keep_their_order() {
    assert_eq!(
        to_json("b = 1\na = 2\nz = {y = 1}\n[t]\nx = 3"),
        "{\n  \"b\": 1,\n  \"a\": 2,\n  \"z\": {\n    \"y\": 1\n  },\n  \"t\": {\n    \"x\": 3\n  }\n}"
    );
}

#[test]
fn dotted_keys_make_tables() {
    assert_eq!(
        to_json("[a]\nb.c = 1\nb.d = 2"),
        "{\n  \"a\": {\n    \"b\": {\n      \"c\": 1,\n      \"d\": 2\n    }\n  }\n}"
    );
}

#[test]
fn an_array_of_tables_is_an_array_of_objects() {
    assert_eq!(
        to_json("[[p]]\nn = \"H\"\n[[p]]\nn = \"N\"\nc = \"g\""),
        "{\n  \"p\": [\n    {\n      \"n\": \"H\"\n    },\n    {\n      \"n\": \"N\",\n      \"c\": \"g\"\n    }\n  ]\n}"
    );
}

#[test]
fn an_inline_table_is_an_object() {
    assert_eq!(
        to_json("x = {a = 1, b = [1, 2]}"),
        "{\n  \"x\": {\n    \"a\": 1,\n    \"b\": [\n      1,\n      2\n    ]\n  }\n}"
    );
}

#[test]
fn dates_and_times_stay_text() {
    assert_eq!(
        to_json("d = 1979-05-27T07:32:00Z\ne = 07:32:00"),
        "{\n  \"d\": \"1979-05-27T07:32:00Z\",\n  \"e\": \"07:32:00\"\n}"
    );
}

#[test]
fn big_integers_and_special_floats() {
    // An integer past the safe range of JavaScript stays exact while it fits
    // in 64 bits, and becomes a float past that; `inf`, `nan` and a float
    // that overflows are kept as the text written.
    assert_eq!(
        to_json("a = 9007199254740993\nb = 18446744073709551616\nc = 1e999\nd = inf\ne = -nan"),
        "{\n  \"a\": 9007199254740993,\n  \"b\": 1.8446744073709552e+19,\n  \"c\": \"1e999\",\n  \"d\": \"inf\",\n  \"e\": \"-nan\"\n}"
    );
}

#[test]
fn a_repeated_key_keeps_the_last_value() {
    assert_eq!(to_json("a = 1\na = 2"), "{\n  \"a\": 2\n}");
}

#[test]
fn a_lone_quote_is_a_line_with_no_equals_sign() {
    // The reading of `main`'s parser, kept: it is a line with no `=`.
    assert_eq!(
        super::toml_to_json_text("\"").unwrap_err(),
        "Invalid TOML: Line 1: expected '=' in key-value pair"
    );
}

#[test]
fn an_unterminated_string_is_narrated() {
    assert_eq!(
        super::toml_to_json_text("a = \"x").unwrap_err(),
        "Invalid TOML: Unterminated string"
    );
}

#[test]
fn a_header_that_never_closes_is_narrated() {
    assert_eq!(
        super::toml_to_json_text("a = 1\n[b").unwrap_err(),
        "Invalid TOML: Line 2: unterminated table header"
    );
}
