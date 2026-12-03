//! The JSON that the converters write is bounded (issues #597 and #610): a
//! document that prints past 64 MiB is an error, as it is on `main`, and one
//! under the limit is written as `serde_json::to_string_pretty` writes it.
//!
//! They are `main`'s tests of the `parsers` wasm crate (its #625), through the
//! public functions of this crate.

#[cfg(test)]
mod output_limit_cases {
    use logic_parsers::{
        generate_sample_json_from_schema, parse_protobuf_schema, xml_to_json, yaml_to_json,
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
