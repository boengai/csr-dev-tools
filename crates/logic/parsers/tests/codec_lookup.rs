//! Issue #821, item 1: the message type the visitor picks is one of the
//! top-level messages (the schema read lists only those), so the codec finds it
//! there before any nested message of the same short name. `main` fixed this in
//! #1025.

#[cfg(test)]
mod codec_lookup_cases {
    use logic_parsers::{
        EntryKind, decode_protobuf, detail, encode_protobuf, entries,
        generate_sample_json_from_schema, parse_protobuf_schema, read_schema,
    };
    use serde_json::Value;

    /// `Outer.Item` is declared before the top-level `Item`, so a first match
    /// over the flattened list takes the nested one.
    const SHADOWED: &str =
        "message Outer { message Item { int32 n = 1; } } message Item { int32 n = 2; }";

    fn output_of(json: &str) -> String {
        let value: Value = serde_json::from_str(json).unwrap_or_default();
        assert_eq!(value["success"], true, "{json}");
        value["output"].as_str().unwrap_or_default().to_owned()
    }

    #[test]
    fn encode_picks_the_top_level_message_over_a_nested_one_of_the_same_name() {
        // Field 2, varint 1 is `10 01`; field 1, varint 1 would be `08 01`.
        let result = encode_protobuf(SHADOWED, "Item", r#"{"n":1}"#, "hex");
        assert_eq!(output_of(&result), "1001");
    }

    #[test]
    fn decode_picks_the_top_level_message_over_a_nested_one_of_the_same_name() {
        let result = decode_protobuf(SHADOWED, "Item", "1001", "hex");
        let value: Value = serde_json::from_str(&output_of(&result)).unwrap_or_default();
        assert_eq!(value["n"], 1);
        // Field 1 is not the top-level message's, so it is skipped, not read.
        let result = decode_protobuf(SHADOWED, "Item", "0801", "hex");
        let value: Value = serde_json::from_str(&output_of(&result)).unwrap_or_default();
        assert_eq!(value["n"], 0);
    }

    #[test]
    fn a_nested_name_no_top_level_message_uses_is_still_found() {
        let schema = "message Outer { message Inner { int32 n = 3; } }";
        let result = encode_protobuf(schema, "Inner", r#"{"n":1}"#, "hex");
        assert_eq!(output_of(&result), "1801");
        let result = decode_protobuf(schema, "Inner", "1801", "hex");
        let value: Value = serde_json::from_str(&output_of(&result)).unwrap_or_default();
        assert_eq!(value["n"], 1);
    }

    #[test]
    fn the_first_nested_message_of_a_name_wins_when_no_top_level_one_has_it() {
        let schema =
            "message A { message X { int32 a = 1; } } message B { message X { int32 b = 1; } }";
        let result = encode_protobuf(schema, "X", r#"{"a":1,"b":2}"#, "hex");
        assert_eq!(output_of(&result), "0801");
    }

    #[test]
    fn a_name_that_exists_nowhere_is_an_error() {
        let result = encode_protobuf(SHADOWED, "Missing", "{}", "hex");
        let value: Value = serde_json::from_str(&result).unwrap_or_default();
        assert_eq!(value["success"], false, "{result}");
        assert_eq!(value["error"], "no such type: Missing");
    }

    /// Protobuf to JSON lists nested messages too, and picks an entry by its
    /// full name, so each of two messages that share a short name shows its own
    /// sample, in either declaration order. `main` needed #1025 for this; the
    /// port had it already.
    #[test]
    fn the_sample_of_each_message_of_a_shared_name_is_its_own() {
        for (source, package) in [
            (
                "message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }",
                "",
            ),
            (
                "message Item { int32 m = 2; } message Outer { message Item { int32 n = 1; } }",
                "",
            ),
            (
                "package p; message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }",
                "p",
            ),
        ] {
            let Ok(schema) = read_schema(source) else {
                unreachable!("{source} is a schema")
            };
            let items: Vec<_> = entries(&schema, Ord::cmp)
                .into_iter()
                .filter(|entry| entry.kind == EntryKind::Message && entry.name == "Item")
                .collect();
            assert_eq!(items.len(), 2, "{source}");
            for entry in items {
                let field = if entry.full_name.ends_with("Outer.Item") {
                    "n"
                } else {
                    "m"
                };
                let Some(Ok(shown)) = detail(&schema, &entry) else {
                    unreachable!("{} has a sample", entry.full_name)
                };
                let sample: Value = serde_json::from_str(&shown.copy).unwrap_or_default();
                let object = sample.as_object().cloned().unwrap_or_default();
                assert_eq!(
                    object.keys().collect::<Vec<_>>(),
                    [field],
                    "{package}.{}",
                    entry.full_name
                );
            }
        }
    }

    /// What `main`'s `generate_sample_json_from_schema` answers (#1025, second
    /// commit): the React wasm reads the picked message by its short name here,
    /// and a top-level message wins over a nested one of the same name.
    #[test]
    fn the_sample_json_is_made_from_the_top_level_message_too() {
        // `Outer.Item` has `n`, the top-level `Item` has `m`.
        let schema =
            "message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }";
        let sample = sample_of(schema, "Item");
        assert!(sample.get("m").is_some(), "{sample}");
        assert!(sample.get("n").is_none(), "{sample}");
    }

    /// A full name (the React page passes one, since Protobuf to JSON lists
    /// nested messages) is that message, whichever comes first.
    #[test]
    fn the_sample_json_of_a_qualified_name_is_that_message_whichever_comes_first() {
        for (schema, package) in [
            (
                "message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }",
                "",
            ),
            (
                "message Item { int32 m = 2; } message Outer { message Item { int32 n = 1; } }",
                "",
            ),
            (
                "package p; message Outer { message Item { int32 n = 1; } } message Item { int32 m = 2; }",
                ".p",
            ),
        ] {
            for (name, field) in [("Outer.Item", "n"), ("Item", "m")] {
                let full_name = format!("{package}.{name}");
                let sample = sample_of(schema, &full_name);
                assert!(sample.get(field).is_some(), "{full_name}: {sample}");
                assert_eq!(
                    sample.as_object().map(serde_json::Map::len),
                    Some(1),
                    "{full_name}: {sample}"
                );
            }
        }
    }

    #[test]
    fn the_sample_json_of_a_name_that_exists_nowhere_is_an_error() {
        let parsed = sample_schema(SHADOWED);
        assert_eq!(
            generate_sample_json_from_schema(&parsed, "Missing"),
            Err("Message 'Missing' not found".to_owned())
        );
    }

    fn sample_schema(source: &str) -> String {
        let parsed: Value =
            serde_json::from_str(&parse_protobuf_schema(source).unwrap_or_default())
                .unwrap_or_default();
        parsed["schema"].to_string()
    }

    fn sample_of(source: &str, message_name: &str) -> Value {
        let sample = generate_sample_json_from_schema(&sample_schema(source), message_name)
            .unwrap_or_default();
        serde_json::from_str(&sample).unwrap_or_default()
    }
}
