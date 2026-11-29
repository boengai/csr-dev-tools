//! Inputs that trapped (`RuntimeError: unreachable`) in `develop`'s wasm build.
//! Those that came from slicing a `str`, or from adding a length to a position
//! on `wasm32`, now return an error. The rest still panic.

use logic_parsers as parsers;

#[track_caller]
fn refuses(result: &Result<String, String>, message: &str) {
    assert_eq!(*result, Err(message.to_string()));
}

#[test]
fn a_yaml_value_that_is_one_quote_is_an_error() {
    let message = "Unterminated quoted string";
    for input in [
        "\"",
        "'",
        "a: \"",
        "a: '",
        "- \"",
        "- k: \"",
        "a: [\"]",
        "{a: \"}",
        "[1, ']",
        "a:\n  - \"",
    ] {
        refuses(&parsers::yaml_to_json(input, 2), message);
        refuses(&parsers::format_yaml(input, 2, false), message);
        assert_eq!(
            parsers::get_yaml_parse_error(input).as_deref(),
            Some(message),
            "{input}"
        );
    }
}

#[test]
fn a_block_scalar_indentation_cut_inside_a_space_is_an_error() {
    // The second line is indented by one ideographic space, three bytes long,
    // and the first by one byte.
    let input = "a: |\n x\n\u{3000}y";
    let message = "Block scalar indentation splits a character";
    refuses(&parsers::yaml_to_json(input, 2), message);
    refuses(&parsers::format_yaml(input, 2, false), message);
    assert_eq!(
        parsers::get_yaml_parse_error(input).as_deref(),
        Some(message)
    );
}

#[test]
fn a_toml_key_part_that_is_one_quote_is_an_error() {
    let message = "Unterminated quoted key";
    for input in ["[\"]", "[a.\"]", "[[\"]]", "[[a.\"]]", "\".\"= 1"] {
        refuses(&parsers::toml_to_json(input), message);
        assert_eq!(
            parsers::get_toml_parse_error(input).as_deref(),
            Some(message),
            "{input}"
        );
    }
}

#[test]
fn a_length_past_the_end_of_the_input_is_an_error() {
    let schema = "message M { string s = 1; }";
    // 2^64 - 1 and 2^32 - 1, which wrapped `position + length` on `wasm32`.
    for input in ["0affffffffffffffffff0141", "0affffffff0f"] {
        assert_eq!(
            parsers::decode_protobuf(schema, "M", input, "hex"),
            r#"{"error":"Unexpected end of buffer reading bytes","success":false}"#,
            "{input}"
        );
    }
}

#[test]
fn a_schema_that_stops_in_some_statements_still_panics() {
    for schema in [
        "syntax =",
        "package",
        "package a.",
        "message",
        "message A { int32",
        "message A { int32 a =",
        "message A { map<",
        "message A { oneof o {",
        "enum",
        "enum E { A =",
        "import",
        "service",
    ] {
        let parsed = std::panic::catch_unwind(|| parsers::parse_protobuf_schema(schema));
        assert!(parsed.is_err(), "{schema}");
    }
    let encoded =
        std::panic::catch_unwind(|| parsers::encode_protobuf("message", "A", "{}", "hex"));
    assert!(encoded.is_err());
}
