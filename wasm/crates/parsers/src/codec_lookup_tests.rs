//! Issue #821, item 1: the message type the user picks is one of the top-level
//! messages (the schema parse lists only those), so it has to be found there
//! before any nested message of the same short name.

use super::*;

/// `Outer.Item` is declared before the top-level `Item`, so a first match over
/// the flattened list takes the nested one.
const SHADOWED: &str =
    "message Outer { message Item { int32 n = 1; } } message Item { int32 n = 2; }";

fn output_of(json: &str) -> String {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(value["success"], true, "{json}");
    value["output"].as_str().unwrap().to_string()
}

#[test]
fn encode_picks_the_top_level_message_over_a_nested_one_of_the_same_name() {
    // field 2, varint 1 is `10 01`; field 1, varint 1 would be `08 01`
    let result = encode_protobuf(SHADOWED, "Item", r#"{"n":1}"#, "hex");
    assert_eq!(output_of(&result), "1001");
}

#[test]
fn decode_picks_the_top_level_message_over_a_nested_one_of_the_same_name() {
    let result = decode_protobuf(SHADOWED, "Item", "1001", "hex");
    let value: serde_json::Value = serde_json::from_str(&output_of(&result)).unwrap();
    assert_eq!(value["n"], 1);
}

#[test]
fn a_nested_name_no_top_level_message_uses_is_still_found() {
    let schema = "message Outer { message Inner { int32 n = 3; } }";
    let result = encode_protobuf(schema, "Inner", r#"{"n":1}"#, "hex");
    assert_eq!(output_of(&result), "1801");
    let result = decode_protobuf(schema, "Inner", "1801", "hex");
    let value: serde_json::Value = serde_json::from_str(&output_of(&result)).unwrap();
    assert_eq!(value["n"], 1);
}

#[test]
fn a_name_that_exists_nowhere_is_an_error() {
    let result = encode_protobuf(SHADOWED, "Missing", "{}", "hex");
    let value: serde_json::Value = serde_json::from_str(&result).unwrap();
    assert_eq!(value["success"], false, "{result}");
}

#[test]
fn the_sample_json_is_made_from_the_top_level_message_too() {
    // `Outer.Item` has `n`, the top-level `Item` has `m`
    let schema = "message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }";
    let parsed: serde_json::Value =
        serde_json::from_str(&parse_protobuf_schema(schema).ok().unwrap()).unwrap();
    let sample = generate_sample_json_from_schema(&parsed["schema"].to_string(), "Item")
        .ok()
        .unwrap();
    let sample: serde_json::Value = serde_json::from_str(&sample).unwrap();
    assert!(sample.get("m").is_some(), "{sample}");
    assert!(sample.get("n").is_none(), "{sample}");
}

#[test]
fn the_sample_json_of_a_qualified_name_is_that_message_whichever_comes_first() {
    for (schema, package) in [
        ("message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }", ""),
        ("message Item { int32 m = 2; } message Outer { message Item { int32 n = 1; } }", ""),
        (
            "package p; message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }",
            ".p",
        ),
    ] {
        let parsed: serde_json::Value =
            serde_json::from_str(&parse_protobuf_schema(schema).ok().unwrap()).unwrap();
        for (name, field) in [("Outer.Item", "n"), ("Item", "m")] {
            let full_name = format!("{package}.{name}");
            let sample =
                generate_sample_json_from_schema(&parsed["schema"].to_string(), &full_name)
                    .ok()
                    .unwrap();
            let sample: serde_json::Value = serde_json::from_str(&sample).unwrap();
            assert!(sample.get(field).is_some(), "{full_name}: {sample}");
            assert_eq!(sample.as_object().unwrap().len(), 1, "{full_name}: {sample}");
        }
    }
}
