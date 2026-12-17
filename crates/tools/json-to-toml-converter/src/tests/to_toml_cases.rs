//! JSON written as TOML: what `main`'s `parsers` package answers for each form.

use super::{json_to_toml_text, to_toml};

#[test]
fn plain_pairs_come_before_tables_in_key_order() {
    assert_eq!(to_toml("{\"b\":1,\"a\":2}"), "b = 1\na = 2\n");
    assert_eq!(
        to_toml("{\"t\":{\"x\":1},\"a\":2}"),
        "a = 2\n\n[t]\nx = 1\n"
    );
}

#[test]
fn an_array_of_objects_is_an_array_of_tables() {
    assert_eq!(
        to_toml(
            "{\"servers\":[{\"ip\":\"1\"},{\"ip\":\"2\"}],\"o\":{\"n\":\"T\",\"d\":{\"x\":1}}}"
        ),
        "[[servers]]\nip = \"1\"\n\n[[servers]]\nip = \"2\"\n\n[o]\nn = \"T\"\nd = {x = 1}\n"
    );
}

#[test]
fn an_object_two_levels_down_is_an_inline_table() {
    assert_eq!(to_toml("{\"a\":{\"b\":{\"c\":1}}}"), "[a]\nb = {c = 1}\n");
}

#[test]
fn a_mixed_array_is_one_inline_array() {
    assert_eq!(to_toml("{\"a\":[{\"b\":1},2]}"), "a = [{b = 1}, 2]\n");
    assert_eq!(to_toml("{\"a\":[1,\"x\",true]}"), "a = [1, \"x\", true]\n");
}

#[test]
fn null_is_an_empty_string_for_toml_has_no_null() {
    assert_eq!(
        to_toml("{\"a\":null,\"b\":[null]}"),
        "a = \"\"\nb = [\"\"]\n"
    );
}

#[test]
fn an_empty_array_writes_nothing_and_an_empty_object_is_a_table() {
    assert_eq!(to_toml("{\"a\":[]}"), "");
    assert_eq!(to_toml("{\"a\":{}}"), "[a]\n");
}

#[test]
fn numbers_are_written_as_floats_past_the_integers() {
    assert_eq!(
        to_toml("{\"a\":18446744073709551616,\"b\":1e21,\"c\":1.0,\"d\":-0}"),
        "a = 1.8446744073709552e+19\nb = 1e+21\nc = 1.0\nd = -0.0\n"
    );
}

#[test]
fn keys_that_are_not_bare_are_quoted_and_strings_are_escaped() {
    assert_eq!(
        to_toml("{\"a b\":\"x\\ny\\u0001\",\"é\":1}"),
        "\"a b\" = \"x\\ny\u{1}\"\n\"é\" = 1\n"
    );
}

#[test]
fn a_repeated_key_keeps_the_last_value() {
    assert_eq!(to_toml("{\"a\":1,\"a\":2}"), "a = 2\n");
}

#[test]
fn a_root_that_is_not_an_object_has_no_toml_form() {
    for source in ["[1,2]", "null", "\"hello\"", "42", "true", "[{\"a\":1}]"] {
        assert_eq!(
            json_to_toml_text(source).unwrap_err(),
            "TOML root must be an object",
            "{source}"
        );
    }
}

#[test]
fn invalid_json_is_narrated() {
    assert_eq!(
        json_to_toml_text("{bad").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}
