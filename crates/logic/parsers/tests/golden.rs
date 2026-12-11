//! Each case in `golden/` is `[function, arguments, result]`. Every result was
//! written by running the wasm build of `develop`'s `parsers` crate, before the
//! split, so these pin its whole output, thrown messages included. The cases
//! that `main`'s fixes for #329 changed (text after a TOML string or a YAML flow
//! collection, TOML escapes and quoted keys, and strict base64) hold the output
//! of `main`'s crate, and so do the YAML cases that `main`'s fix for #709 changed
//! (`b7246b85`: a leading `---`, later documents, anchored blocks, block
//! scalars) and for #761 (`1dd41908`: a comment after a value, blanks or a tab
//! around a colon, `yes` quoted by JSON to YAML). Inputs that trapped are in
//! `traps.rs`.

use logic_parsers as parsers;
use serde_json::{Value, json};

/// The result of one call, shaped like a case's third item.
fn call(function: &str, args: &[Value]) -> Value {
    let text = |at: usize| {
        args[at]
            .as_str()
            .unwrap_or_else(|| unreachable!("a string"))
    };
    let indent = |at: usize| {
        let number = args[at].as_u64().and_then(|n| u32::try_from(n).ok());
        number.unwrap_or_else(|| unreachable!("an indent"))
    };
    let fallible = |result: Result<String, String>| match result {
        Ok(output) => json!({ "ok": output }),
        Err(error) => json!({ "err": error }),
    };
    let optional = |error: Option<String>| match error {
        Some(error) => json!({ "ok": error }),
        None => json!({ "none": true }),
    };
    let string = |output: String| json!({ "ok": output });

    match function {
        "xml_to_json" => fallible(parsers::xml_to_json(text(0))),
        "json_to_xml" => fallible(parsers::json_to_xml(text(0))),
        "get_xml_parse_error" => optional(parsers::get_xml_parse_error(text(0))),
        "toml_to_json" => fallible(parsers::toml_to_json(text(0))),
        "json_to_toml" => fallible(parsers::json_to_toml(text(0))),
        "get_toml_parse_error" => optional(parsers::get_toml_parse_error(text(0))),
        "yaml_to_json" => fallible(parsers::yaml_to_json(text(0), indent(1))),
        "json_to_yaml" => fallible(parsers::json_to_yaml(text(0))),
        "format_yaml" => fallible(parsers::format_yaml(
            text(0),
            indent(1),
            args[2] == Value::Bool(true),
        )),
        "get_yaml_parse_error" => optional(parsers::get_yaml_parse_error(text(0))),
        "parse_protobuf_schema" => fallible(parsers::parse_protobuf_schema(text(0))),
        "generate_sample_json_from_schema" => {
            fallible(parsers::generate_sample_json_from_schema(text(0), text(1)))
        }
        "encode_protobuf" => string(parsers::encode_protobuf(text(0), text(1), text(2), text(3))),
        "decode_protobuf" => string(parsers::decode_protobuf(text(0), text(1), text(2), text(3))),
        "detect_protobuf_format" => string(parsers::detect_protobuf_format(text(0))),
        _ => unreachable!("unknown function {function}"),
    }
}

/// Fails with every case of `file` whose result differs.
fn check(file: &str) {
    let cases: Vec<(String, Vec<Value>, Value)> =
        serde_json::from_str(file).unwrap_or_else(|error| unreachable!("{error}"));
    assert_ne!(cases.len(), 0);
    let differences: Vec<String> = cases
        .iter()
        .filter_map(|(function, args, expected)| {
            let actual = call(function, args);
            (actual != *expected)
                .then(|| format!("{function} {args:?}\n  want {expected}\n  got  {actual}"))
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} differ:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn xml_matches_develop() {
    check(include_str!("golden/xml.json"));
}

#[test]
fn toml_matches_develop() {
    check(include_str!("golden/toml.json"));
}

#[test]
fn yaml_matches_develop() {
    check(include_str!("golden/yaml.json"));
}

#[test]
fn protobuf_schemas_match_develop() {
    check(include_str!("golden/protobuf_schema.json"));
}

#[test]
fn protobuf_samples_match_develop() {
    check(include_str!("golden/protobuf_sample.json"));
}

#[test]
fn protobuf_codec_matches_develop() {
    check(include_str!("golden/protobuf_codec.json"));
}
