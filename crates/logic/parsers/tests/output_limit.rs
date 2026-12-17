//! The JSON that the converters write is bounded (issues #597 and #610): a
//! document that prints past 64 MiB is an error, as it is on `main`, and one
//! under the limit is written as `serde_json::to_string_pretty` writes it.
//!
//! They are `main`'s tests of the `parsers` wasm crate (its #625), through the
//! public functions of this crate.

#[cfg(test)]
mod output_limit_cases {
    use logic_parsers::{
        format_yaml, generate_sample_json_from_schema, json_to_yaml, parse_protobuf_schema,
        xml_to_json, yaml_to_json,
    };
    use serde_json::Value;
    use std::fmt::Write;

    const TOO_LARGE: &str = "Output is too large (more than 64 MiB)";

    /// `leaves` leaf elements at the deepest level (127 `<d>` ancestors under the
    /// root, so 128 levels): a leaf is 8 bytes of XML and about 260 of indented JSON.
    fn deep_leaf_xml(leaves: usize) -> String {
        let depth = 126;
        format!(
            "<r>{}{}{}</r>",
            "<d>".repeat(depth),
            "<a>1</a>".repeat(leaves),
            "</d>".repeat(depth)
        )
    }

    #[test]
    fn a_leaf_heavy_deep_xml_document_is_too_large_as_json() {
        // About 2 MB of XML, over 64 MiB of JSON.
        let xml = deep_leaf_xml(300_000);
        assert!(xml.len() < 3_000_000);
        assert_eq!(xml_to_json(&xml), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn a_leaf_heavy_deep_xml_document_under_the_limit_still_converts() {
        let json = xml_to_json(&deep_leaf_xml(1_000)).unwrap();
        // Too deep for `serde_json` to read back, so the text is checked as text.
        assert!(json.starts_with("{\n  \"r\": {\n    \"d\": {\n"));
        assert!(json.ends_with("\n  }\n}"));
        assert!(json.len() > 200_000);
        assert!(json.lines().count() > 1_000);
    }

    #[test]
    fn yaml_to_json_is_bounded_too() {
        // A flow list nested to the limit, with a leaf-heavy innermost list, at the
        // widest indent: each leaf is indented by 128 levels of 16 spaces.
        let yaml = format!(
            "{}{}{}",
            "[".repeat(120),
            vec!["1"; 40_000].join(","),
            "]".repeat(120)
        );
        assert_eq!(yaml_to_json(&yaml, 16), Err(TOO_LARGE.to_string()));
        assert!(yaml_to_json("[1, 2]", 16).is_ok());
    }

    /// A list nested 120 deep, with `leaves` ones in the innermost, as flow YAML
    /// (the same text is JSON).
    fn deep_list(leaves: usize) -> String {
        format!(
            "{}{}{}",
            "[".repeat(120),
            vec!["1"; leaves].join(","),
            "]".repeat(120)
        )
    }

    #[test]
    fn format_yaml_is_bounded_too() {
        // Each leaf is written as a dash indented by 120 levels of 16 spaces: 40,000 of
        // them are about 77 MB from 80 KB of source.
        let yaml = deep_list(40_000);
        assert_eq!(format_yaml(&yaml, 16, false), Err(TOO_LARGE.to_string()));
        assert_eq!(format_yaml(&yaml, 16, true), Err(TOO_LARGE.to_string()));
        assert!(format_yaml("[1, 2]", 16, false).is_ok());
    }

    #[test]
    fn format_yaml_under_the_limit_still_writes_every_line() {
        let text = format_yaml(&deep_list(1_000), 2, false).unwrap();
        assert_eq!(text.lines().count(), 120 + 1_000 - 1);
        assert!(text.len() > 200_000);
    }

    #[test]
    fn json_to_yaml_is_bounded_too() {
        // 300,000 leaves under 120 levels of two spaces: about 72 MB from 600 KB of JSON.
        let json = deep_list(300_000);
        assert!(json.len() < 700_000);
        assert_eq!(json_to_yaml(&json), Err(TOO_LARGE.to_string()));
        assert!(json_to_yaml("[1, 2]").is_ok());
    }

    /// The schema of `levels` messages, each with `fan` fields of the next one: no
    /// cycle for the sample to stop at, and `fan` to the `levels` leaves.
    fn fan_out_schema(levels: usize, fan: usize) -> String {
        let mut proto = String::from("syntax = \"proto3\";\n");
        for level in 0..levels {
            writeln!(proto, "message M{level} {{").unwrap();
            for field in 0..fan {
                writeln!(proto, "  M{} f{field} = {};", level + 1, field + 1).unwrap();
            }
            proto.push_str("}\n");
        }
        writeln!(proto, "message M{levels} {{ string leaf = 1; }}").unwrap();
        let parsed: Value = serde_json::from_str(&parse_protobuf_schema(&proto).unwrap()).unwrap();
        assert_eq!(parsed["success"], true, "{parsed}");
        parsed["schema"].to_string()
    }

    #[test]
    fn a_fan_out_of_messages_is_refused_before_the_tree_is_built() {
        // 10^12 leaves from 13 small messages.
        let schema = fan_out_schema(12, 10);
        assert_eq!(
            generate_sample_json_from_schema(&schema, "M0"),
            Err(TOO_LARGE.to_string())
        );
    }

    #[test]
    fn a_small_schema_is_sampled_as_before() {
        let schema = fan_out_schema(2, 2);
        let sample = generate_sample_json_from_schema(&schema, "M0").unwrap();
        let value: Value = serde_json::from_str(&sample).unwrap();
        assert_eq!(sample, serde_json::to_string_pretty(&value).unwrap());
        assert_eq!(value["f1"]["f0"]["leaf"], "");
    }
}
