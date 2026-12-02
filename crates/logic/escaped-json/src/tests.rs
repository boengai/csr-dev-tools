//! Each case of `main`'s `src/utils/escaped-json.spec.ts`, and what the
//! corpus (`tests/javascript.rs`) does not say in words.

use super::*;

fn stringify(input: &str) -> String {
    stringify_json(input, false).unwrap()
}

fn parse(input: &str) -> String {
    parse_stringified_json(input).unwrap()
}

/// `should escape JSON string`.
#[test]
fn json_is_escaped_as_the_inside_of_a_string() {
    assert_eq!(
        stringify(r#"{"name":"John","age":30}"#),
        r#"{\"name\":\"John\",\"age\":30}"#
    );
}

/// `should handle JSON with newlines`.
#[test]
fn a_newline_is_written_as_a_backslash_and_an_n() {
    assert_eq!(
        stringify("{\n  \"name\": \"John\"\n}"),
        r#"{\n  \"name\": \"John\"\n}"#
    );
}

/// `should double-escape when option enabled`.
#[test]
fn double_escape_escapes_the_result_again() {
    let twice = stringify_json(r#"{"a":1}"#, true).unwrap();
    assert_eq!(twice, r#"{\\\"a\\\":1}"#);
    assert!(twice.contains("\\\\"));
    assert_ne!(twice, stringify(r#"{"a":1}"#));
}

/// `should throw on invalid JSON`.
#[test]
fn text_that_is_not_json_is_an_error_in_either_escape() {
    assert!(stringify_json("{bad}", false).is_err());
    assert!(stringify_json("{bad}", true).is_err());
}

/// `should throw on empty input`, and the blank source of the Tool, which is
/// whitespace: `String.prototype.trim`'s, so U+00A0 and U+FEFF are blank and
/// U+0085 is not.
#[test]
fn a_blank_source_is_empty_input_in_both_directions() {
    for blank in [
        "",
        " ",
        "\n\t",
        "\u{a0}",
        "\u{feff}",
        " \u{2028} ",
        "\u{3000}",
    ] {
        assert_eq!(stringify_json(blank, false), Err("Empty input".to_owned()));
        assert_eq!(parse_stringified_json(blank), Err("Empty input".to_owned()));
    }
    let nel = stringify_json("\u{85}", false).unwrap_err();
    assert!(nel.starts_with("Invalid JSON: "), "{nel}");
}

/// `should unescape and pretty-print JSON`.
#[test]
fn an_escaped_string_is_read_and_written_with_two_spaces() {
    assert_eq!(
        parse(r#"{\"name\":\"John\",\"age\":30}"#),
        "{\n  \"name\": \"John\",\n  \"age\": 30\n}"
    );
}

/// `should throw on invalid input`: `not-escaped-json` is a string, and not
/// JSON.
#[test]
fn a_string_that_does_not_hold_json_is_an_error() {
    let error = parse_stringified_json("not-escaped-json").unwrap_err();
    assert!(error.starts_with("Invalid JSON: "), "{error}");
}

#[test]
fn a_string_that_is_not_a_json_string_is_an_error_of_its_own() {
    for bad in [r#"a"b"#, r"\x", r"\u12", r"abc\", "a\nb"] {
        assert_eq!(
            parse_stringified_json(bad),
            Err("Invalid escaped JSON string".to_owned()),
            "{bad:?}"
        );
    }
}

/// The reason the shell shows is `json-tools`', as `main` narrates it, read
/// from the trimmed source.
#[test]
fn the_reason_for_a_source_that_is_not_json_is_the_json_tools_reason() {
    assert_eq!(
        stringify_json("{bad}", false),
        Err("Invalid JSON: key must be a string at line 1 column 2".to_owned())
    );
    assert_eq!(
        stringify_json("  {bad}", false),
        Err("Invalid JSON: key must be a string at line 1 column 2".to_owned())
    );
}

/// The shell narrates nothing in Parse mode, and the Tool gives the reason of
/// the parser it has.
#[test]
fn the_reason_for_a_string_that_is_not_json_is_the_parsers() {
    assert_eq!(
        parse_stringified_json(r#"{\"a\":"#),
        Err("Invalid JSON: EOF while parsing a value at line 1 column 5".to_owned())
    );
}

/// The source is escaped as it is, and not as the value it holds is written.
#[test]
fn the_source_keeps_its_spacing_its_key_order_and_its_numbers() {
    assert_eq!(
        stringify("{ \"b\" : 1.50,\n\"a\":1e2 }"),
        r#"{ \"b\" : 1.50,\n\"a\":1e2 }"#
    );
    assert_eq!(stringify("  [1]  "), "  [1]  ");
}

/// `JSON.parse` reads these, and a value built from them would not be: 129
/// levels, a number a double cannot hold.
#[test]
fn a_source_is_checked_for_what_json_parse_accepts_and_not_for_what_it_builds() {
    let deep = format!("{}{}", "[".repeat(300), "]".repeat(300));
    assert_eq!(stringify(&deep), deep);
    assert_eq!(stringify("[1e999]"), "[1e999]");
    assert!(stringify_json("[1,]", false).is_err());
    assert!(stringify_json("[1] x", false).is_err());
    assert!(stringify_json("01", false).is_err());
    assert!(stringify_json("{'a':1}", false).is_err());
}

#[test]
fn a_string_is_written_with_the_escapes_of_json_stringify() {
    assert_eq!(parse(r#"\"a\\u0041\\n\\u007f\\/\""#), "\"aA\\n\u{7f}/\"");
    assert_eq!(parse(r#"\"\\u001f\\ud83d\\ude00\""#), "\"\\u001f😀\"");
}

/// What `JSON.stringify(value, null, 2)` writes.
#[test]
fn a_value_is_written_as_json_stringify_writes_it() {
    assert_eq!(parse("[]"), "[]");
    assert_eq!(parse("{}"), "{}");
    assert_eq!(parse("[[],{}]"), "[\n  [],\n  {}\n]");
    assert_eq!(
        parse(r#"{\"a\":{\"b\":[1,{\"c\":null}],\"d\":true}}"#),
        "{\n  \"a\": {\n    \"b\": [\n      1,\n      {\n        \"c\": null\n      }\n    ],\n    \"d\": true\n  }\n}"
    );
    assert_eq!(parse("true"), "true");
    assert_eq!(parse(r#"\"x\""#), "\"x\"");
}

#[test]
fn a_number_is_written_as_the_double_it_reads_as() {
    let numbers = "[1.0,1.50,1e2,1E+2,-0,0.1e1,1e21,1e-7,1e20,1e-6,5e-324,123456789012345678901234,9007199254740993,0.30000000000000004]";
    assert_eq!(
        parse(numbers).split_whitespace().collect::<Vec<_>>(),
        [
            "[",
            "1,",
            "1.5,",
            "100,",
            "100,",
            "0,",
            "1,",
            "1e+21,",
            "1e-7,",
            "100000000000000000000,",
            "0.000001,",
            "5e-324,",
            "1.2345678901234569e+23,",
            "9007199254740992,",
            "0.30000000000000004",
            "]"
        ]
    );
}

/// An object keeps its keys in the order they came, but for the array
/// indices, which come first, ascending.
#[test]
fn the_keys_that_are_array_indices_come_first_in_ascending_order() {
    assert_eq!(
        parse(r#"{\"b\":1,\"10\":2,\"a\":3,\"2\":4,\"01\":5,\"-1\":6,\"4294967295\":7,\"4294967294\":8,\"+3\":9,\"1.5\":10}"#)
            .lines()
            .skip(1)
            .map(|line| line.trim().split(':').next().unwrap_or("").to_owned())
            .collect::<Vec<_>>(),
        [
            "\"2\"", "\"10\"", "\"4294967294\"", "\"b\"", "\"a\"", "\"01\"", "\"-1\"", "\"4294967295\"", "\"+3\"", "\"1.5\"", "}"
        ]
    );
}

/// A key that comes twice keeps the place of the first and the value of the
/// last.
#[test]
fn a_key_that_comes_twice_has_the_last_value_in_the_first_place() {
    assert_eq!(
        parse(r#"{\"a\":1,\"b\":2,\"a\":3}"#),
        "{\n  \"a\": 3,\n  \"b\": 2\n}"
    );
}

/// `main` holds a lone surrogate as it is, and writes it back as `\ud800`. A
/// Rust `String` cannot hold one, and the Tool has the U+FFFD that the page
/// shows for it.
#[test]
fn a_lone_surrogate_is_the_replacement_character() {
    assert_eq!(parse(r#"\"\ud800\""#), "\"\u{fffd}\"");
    assert_eq!(parse(r#"\"\\ud800\""#), "\"\u{fffd}\"");
}

/// `main` reads a number past a double as `Infinity`, and writes `null`; and
/// builds a value as deep as it comes. The Tool builds the value with a
/// parser that does neither.
#[test]
fn a_value_the_parser_cannot_build_is_an_error() {
    assert_eq!(
        parse_stringified_json("[1e999]"),
        Err("Invalid JSON: number out of range at line 1 column 6".to_owned())
    );
    let deep = format!("{}{}", "[".repeat(128), "]".repeat(128));
    assert_eq!(
        parse_stringified_json(&deep),
        Err("Invalid JSON: recursion limit exceeded at line 1 column 128".to_owned())
    );
    let edge = format!("{}{}", "[".repeat(127), "]".repeat(127));
    assert!(parse_stringified_json(&edge).is_ok());
}

/// A surrogate pair that is half an escape of the string and half an escape of
/// the JSON inside it is one character, as `JSON.parse` joins them.
#[test]
fn a_pair_split_over_the_two_layers_is_one_character() {
    assert_eq!(parse(r#"\"\\ud83d\ude00\""#), "\"😀\"");
    assert_eq!(parse(r#"\"\ud83d\\ude00\""#), "\"😀\"");
    assert_eq!(parse(r#"\"\\ud83d\\ude00\""#), "\"😀\"");
    assert_eq!(parse(r#"\"\ud83d\ude00\""#), "\"😀\"");
    assert_eq!(parse(r#"\"\ude00\\ud83d\""#), "\"\u{fffd}\u{fffd}\"");
}

/// A backslash and then a surrogate that the string's escape leaves alone is
/// not an escape of the JSON, as `main`'s `JSON.parse` finds it; and two
/// surrogates alone are the one replacement character, so two keys are one.
#[test]
fn a_backslash_before_a_surrogate_alone_is_not_an_escape() {
    let error = parse_stringified_json(r#"\"\\\ud800\""#).unwrap_err();
    assert!(error.starts_with("Invalid JSON: "), "{error}");
    assert_eq!(parse(r#"\"\\\\ud800\""#), "\"\\\\ud800\"");
    assert_eq!(
        parse(r#"{\"\ud800\":1,\"\ud801\":2}"#),
        "{\n  \"\u{fffd}\": 2\n}"
    );
}
