//! Inputs that trapped (`RuntimeError: unreachable`) in `develop`'s wasm build.
//! Each now returns an error, or is read as `main` reads it since its fix for
//! them (#329): a lone quote is text, not a trap.

use logic_parsers as parsers;

#[track_caller]
fn refuses(result: &Result<String, String>, message: &str) {
    assert_eq!(*result, Err(message.to_string()));
}

#[test]
fn a_yaml_value_that_is_one_quote_is_text() {
    for (input, json) in [
        ("\"", "\"\\\"\""),
        ("a: \"", "{\n  \"a\": \"\\\"\"\n}"),
        ("a: '", "{\n  \"a\": \"'\"\n}"),
        ("- \"", "[\n  \"\\\"\"\n]"),
        ("a: [\"]", "{\n  \"a\": [\n    \"\\\"\"\n  ]\n}"),
    ] {
        assert_eq!(
            parsers::yaml_to_json(input, 2).as_deref(),
            Ok(json),
            "{input}"
        );
        assert!(parsers::format_yaml(input, 2, false).is_ok(), "{input}");
        assert_eq!(parsers::get_yaml_parse_error(input), None, "{input}");
    }
    for input in ["- k: \"", "{a: \"}", "[1, ']", "a:\n  - \""] {
        assert!(parsers::yaml_to_json(input, 2).is_ok(), "{input}");
        assert_eq!(parsers::get_yaml_parse_error(input), None, "{input}");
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
fn a_toml_key_part_that_is_one_quote_is_text() {
    assert_eq!(
        parsers::toml_to_json("[\"]\na = 1").as_deref(),
        Ok("{\n  \"\\\"\": {\n    \"a\": 1\n  }\n}")
    );
    for input in ["[\"]", "[a.\"]", "[[\"]]", "[[a.\"]]", "\".\"= 1"] {
        assert!(parsers::toml_to_json(input).is_ok(), "{input}");
        assert_eq!(parsers::get_toml_parse_error(input), None, "{input}");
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
fn a_schema_that_stops_in_a_statement_is_an_error() {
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
        let parsed = parsers::parse_protobuf_schema(schema).unwrap_or_else(|e| e);
        assert!(parsed.contains("\"success\":false"), "{schema}: {parsed}");
        let encoded = parsers::encode_protobuf(schema, "A", "{}", "hex");
        assert!(encoded.contains("\"success\":false"), "{schema}: {encoded}");
    }
}
