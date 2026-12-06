//! Regression tests for issue #329: traps on truncated / deeply nested input,
//! unbounded indent, silently wrong base64, and silently dropped text.
//!
//! They were `main`'s tests of the `parsers` wasm crate. The memory bound of
//! its base64 decoder is not asserted here: it was measured with a counting
//! allocator, and `unsafe` is forbidden.

#[cfg(test)]
mod hardening_cases {
    use logic_parsers::{
        decode_protobuf, encode_protobuf, format_yaml, parse_protobuf_schema, toml_to_json,
        xml_to_json, yaml_to_json,
    };
    use serde_json::Value;

    fn read(json: Result<String, String>) -> Result<Value, String> {
        json.map(|json| serde_json::from_str(&json).unwrap_or(Value::Null))
    }

    fn yaml_value(source: &str) -> Result<Value, String> {
        read(yaml_to_json(source, 2))
    }

    fn toml_value(source: &str) -> Result<Value, String> {
        read(toml_to_json(source))
    }

    fn xml_value(source: &str) -> Result<Value, String> {
        read(xml_to_json(source))
    }

    /// The wasm stack is 1 MiB by default; running the deep-nesting cases on a
    /// thread of the same size proves the depth limit is reached before it.
    fn on_wasm_sized_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(f)
            .unwrap_or_else(|error| unreachable!("{error}"))
            .join()
            .unwrap_or_else(|_| unreachable!("the thread panicked"))
    }

    const DEEP: usize = 10_000;
    /// Depth for indented block fixtures, whose size grows with the square of the
    /// depth: well past the 128-level limit (and twice it) while staying a few MB.
    const DEEP_INDENTED: usize = 2_000;

    fn schema_error(source: &str) -> Option<String> {
        let json = parse_protobuf_schema(source).ok()?;
        let value: serde_json::Value = serde_json::from_str(&json).unwrap_or(Value::Null);
        if value["success"] == true {
            None
        } else {
            Some(value["error"].as_str().unwrap_or_default().to_string())
        }
    }

    fn codec_error(json: &str) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(json).unwrap_or(Value::Null);
        if value["success"] == true {
            None
        } else {
            Some(value["error"].as_str().unwrap_or_default().to_string())
        }
    }

    // -- 1. a .proto that stops partway through a statement --

    const TRUNCATED_STATEMENTS: &[&str] = &[
        "message",
        "syntax =",
        "package a.",
        "message A { int32 a =",
        "message A { map<",
        "enum E { A =",
        "import",
        "service",
    ];

    #[test]
    fn a_schema_that_stops_in_a_statement_is_an_error() {
        for source in TRUNCATED_STATEMENTS {
            assert!(
                schema_error(source).is_some(),
                "parse_protobuf_schema({source:?}) should report an error"
            );
            let encoded = encode_protobuf(source, "A", "{}", "hex");
            assert!(
                codec_error(&encoded).is_some(),
                "encode_protobuf({source:?}) should report an error"
            );
            let decoded = decode_protobuf(source, "A", "00", "hex");
            assert!(
                codec_error(&decoded).is_some(),
                "decode_protobuf({source:?}) should report an error"
            );
        }
    }

    const VALID_SCHEMAS: &[&str] = &[
        r#"syntax = "proto3";
package example.v1;
import "other.proto";
option java_package = "com.example";

message Person {
  string name = 1;
  int32 id = 2 [deprecated = true];
  repeated string emails = 3;
  map<string, int32> scores = 4;
  reserved 9, 10 to 12;
  oneof contact {
    string phone = 5;
    string fax = 6;
  }
  enum Kind { UNKNOWN = 0; HOME = 1; }
  message Inner { optional bool flag = 1; }
  Kind kind = 7;
  example.v1.Person.Inner inner = 8;
}

enum Status { OK = 0; FAILED = 1; }

service Greeter {
  rpc Hello (Person) returns (Person);
}
"#,
        "syntax = \"proto3\";\nmessage M { bytes b = 1; uint64 n = 2; }\n",
    ];

    #[test]
    fn every_prefix_of_a_valid_schema_returns_without_panicking() {
        for source in VALID_SCHEMAS {
            let mut cuts: Vec<usize> = source.char_indices().map(|(i, _)| i).collect();
            cuts.push(source.len());
            for cut in cuts {
                let prefix = source.get(..cut).unwrap_or_default();
                for (what, call) in [("parse", 0), ("encode", 1), ("decode", 2)] {
                    let outcome = std::panic::catch_unwind(|| match call {
                        0 => {
                            drop(parse_protobuf_schema(prefix));
                        }
                        1 => {
                            drop(encode_protobuf(prefix, "Person", "{}", "hex"));
                        }
                        _ => {
                            drop(decode_protobuf(prefix, "Person", "0a00", "hex"));
                        }
                    });
                    assert!(outcome.is_ok(), "{what} panicked on prefix {prefix:?}");
                }
            }
        }
    }

    // -- 2. nesting depth --

    #[test]
    fn deeply_nested_proto_messages_are_an_error() {
        on_wasm_sized_stack(|| {
            let source = "message A { ".repeat(DEEP);
            let error = schema_error(&source).expect("an error");
            assert!(error.to_lowercase().contains("deep"), "{error}");
        });
    }

    #[test]
    fn deeply_nested_yaml_flow_collections_are_an_error() {
        on_wasm_sized_stack(|| {
            for (open, close) in [("[", "]"), ("{a: ", "}")] {
                let source = format!("{}1{}", open.repeat(DEEP), close.repeat(DEEP));
                let error = yaml_value(&source).unwrap_err();
                assert!(error.to_lowercase().contains("deep"), "{error}");
            }
        });
    }

    #[test]
    fn deeply_nested_yaml_blocks_are_an_error() {
        on_wasm_sized_stack(|| {
            let mut maps = String::new();
            let mut seqs = String::new();
            for level in 0..DEEP_INDENTED {
                maps.push_str(&" ".repeat(level));
                maps.push_str("a:\n");
                seqs.push_str(&" ".repeat(level));
                seqs.push_str("-\n");
            }
            for source in [maps, seqs] {
                let error = yaml_value(&source).unwrap_err();
                assert!(error.to_lowercase().contains("deep"), "{error}");
            }
        });
    }

    #[test]
    fn deeply_nested_toml_values_are_an_error() {
        on_wasm_sized_stack(|| {
            let arrays = format!("a = {}1{}", "[".repeat(DEEP), "]".repeat(DEEP));
            let tables = format!("a = {}1{}", "{a = ".repeat(DEEP), "}".repeat(DEEP));
            for source in [arrays, tables] {
                let error = toml_value(&source).unwrap_err();
                assert!(error.to_lowercase().contains("deep"), "{error}");
            }
        });
    }

    #[test]
    fn deeply_nested_xml_is_an_error() {
        on_wasm_sized_stack(|| {
            let source = format!("{}x{}", "<a>".repeat(DEEP), "</a>".repeat(DEEP));
            let error = xml_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
        });
    }

    #[test]
    fn deeply_nested_protobuf_wire_data_is_an_error() {
        on_wasm_sized_stack(|| {
            // message A { A a = 1; } with each level wrapped in a length-delimited field
            let mut payload: Vec<u8> = Vec::new();
            for _ in 0..DEEP {
                let mut wrapped = vec![0x0a];
                let mut len = payload.len() as u64;
                loop {
                    let byte = (len & 0x7f) as u8;
                    len >>= 7;
                    if len == 0 {
                        wrapped.push(byte);
                        break;
                    }
                    wrapped.push(byte | 0x80);
                }
                wrapped.extend_from_slice(&payload);
                payload = wrapped;
            }
            let hex: String = payload
                .iter()
                .flat_map(|byte| [byte >> 4, byte & 15])
                .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
                .collect();
            let result = decode_protobuf("message A { A a = 1; }", "A", &hex, "hex");
            let error = codec_error(&result).expect("an error");
            assert!(error.to_lowercase().contains("deep"), "{error}");
        });
    }

    #[test]
    fn nesting_up_to_the_limit_still_parses() {
        on_wasm_sized_stack(|| {
            let depth = 100;
            let flow = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
            assert!(yaml_value(&flow).is_ok());
            let toml = format!("a = {}1{}", "[".repeat(depth), "]".repeat(depth));
            assert!(toml_value(&toml).is_ok());
            let xml = format!("{}x{}", "<a>".repeat(depth), "</a>".repeat(depth));
            assert!(xml_value(&xml).is_ok());
            let proto = format!("{}{}", "message A { ".repeat(depth), "} ".repeat(depth));
            let parsed = parse_protobuf_schema(&proto).ok().unwrap();
            assert!(parsed.contains("\"success\":true"), "{parsed}");
        });
    }

    // -- 3. YAML indent --

    #[test]
    fn a_huge_yaml_indent_is_an_error() {
        assert!(yaml_to_json("a: 1", u32::MAX).is_err());
        assert!(format_yaml("a: 1", u32::MAX, false).is_err());
    }

    #[test]
    fn a_normal_yaml_indent_still_works() {
        assert_eq!(yaml_to_json("a: 1", 2).unwrap(), "{\n  \"a\": 1\n}");
        assert_eq!(yaml_to_json("a: 1", 0).unwrap(), "{\n\"a\": 1\n}");
        assert!(format_yaml("a:\n  b: 1", 4, false).is_ok());
    }

    // -- 4. base64 --

    #[test]
    fn base64_with_an_unknown_character_in_any_place_is_an_error() {
        let schema = "message M { bytes b = 1; }";
        for input in [
            "CgNBQU!=",
            "CgNBQ!E=",
            "CgNB!UE=",
            "Cg!BQUE=",
            "!gNBQUE=",
            "CgNBQUE=\u{e9}",
        ] {
            let result = decode_protobuf(schema, "M", input, "base64");
            assert!(
                codec_error(&result).is_some(),
                "{input:?} decoded without an error: {result}"
            );
        }
    }

    #[test]
    fn base64_padding_in_the_middle_is_an_error() {
        let result = decode_protobuf("message M { bytes b = 1; }", "M", "Cg=NBQUE=", "base64");
        assert!(codec_error(&result).is_some(), "{result}");
    }

    #[test]
    fn valid_base64_still_decodes() {
        let schema = "message M { bytes b = 1; }";
        let encoded = encode_protobuf(schema, "M", r#"{"b":"QUFB"}"#, "base64");
        let value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        let base64 = value["output"].as_str().unwrap().to_string();
        let decoded = decode_protobuf(schema, "M", &base64, "base64");
        let value: serde_json::Value = serde_json::from_str(&decoded).unwrap();
        assert_eq!(value["success"], true, "{decoded}");
        // the encoder stores the string "QUFB" as is, and the decoder shows those bytes in base64
        assert!(
            value["output"].as_str().unwrap().contains("UVVGQg=="),
            "{decoded}"
        );
    }

    // -- 5. silently dropped text --

    #[test]
    fn a_toml_string_keeps_its_escaped_quote() {
        let value = toml_value(r#"a = "x\"y""#).unwrap();
        assert_eq!(value["a"], "x\"y");
    }

    #[test]
    fn a_toml_string_ending_in_an_escaped_backslash_ends_there() {
        let value = toml_value(r#"a = "x\\""#).unwrap();
        assert_eq!(value["a"], "x\\");
        let value = toml_value(r#"a = "\\n""#).unwrap();
        assert_eq!(value["a"], "\\n");
    }

    #[test]
    fn a_toml_string_in_an_array_keeps_its_escaped_quote() {
        let value = toml_value(r#"a = ["x\"y", "z"]"#).unwrap();
        assert_eq!(value["a"][0], "x\"y");
        assert_eq!(value["a"][1], "z");
    }

    #[test]
    fn text_after_a_toml_string_is_an_error_not_dropped() {
        assert!(toml_value(r#"a = "x" junk"#).is_err());
        assert!(toml_value("a = 'x' junk").is_err());
        let value = toml_value("a = \"x\" # note").unwrap();
        assert_eq!(value["a"], "x");
    }

    #[test]
    fn a_yaml_document_starting_with_a_flow_collection_rejects_trailing_text() {
        assert!(yaml_value("[1] dropped").is_err());
        assert!(yaml_value("{a: 1} dropped").is_err());
        assert!(yaml_value("[1]\nb: 2").is_err());
    }

    #[test]
    fn a_yaml_flow_collection_may_be_followed_by_a_comment() {
        assert_eq!(yaml_value("[1] # one").unwrap(), serde_json::json!([1]));
        assert_eq!(
            yaml_value("[1,\n 2]\n# end").unwrap(),
            serde_json::json!([1, 2])
        );
    }

    // -- adjacent slicing traps found while reading the same parsers --

    #[test]
    fn a_lone_quote_is_not_a_trap() {
        assert!(yaml_value("a: \"").is_ok());
        assert!(yaml_value("- '").is_ok());
        assert!(toml_value("[\"]\na = 1").is_ok());
    }

    // -- review round: regressions and gaps found by review of the first fix --

    #[test]
    fn an_empty_or_single_line_triple_quoted_toml_string_parses() {
        for (source, expected) in [
            ("a = \"\"\"\"\"\"", ""),
            ("a = ''''''", ""),
            ("a = \"\"\"x\"\"\"", "x"),
            ("a = '''x'''", "x"),
            ("a = \"\"\"x\\ty\"\"\" # note", "x\ty"),
            ("a = '''x\\ty'''", "x\\ty"),
        ] {
            let value = toml_value(source).unwrap_or_else(|e| panic!("{source:?}: {e}"));
            assert_eq!(value["a"], expected, "{source:?}");
        }
        assert!(toml_value("a = \"\"\"\"\"\" junk").is_err());
        assert!(toml_value("a = '''x'' junk").is_err());
    }

    #[test]
    fn a_yaml_flow_collection_may_be_followed_by_document_markers() {
        for source in [
            "[1, 2]\n...",
            "{a: 1}\n...\n",
            "[1]\n\n# c\n...  # end\n",
            "---\n[1]",
            "[1]\n---",
        ] {
            let result = yaml_value(source);
            assert!(result.is_ok(), "{source:?}: {result:?}");
        }
        assert_eq!(
            yaml_value("[1, 2]\n...").unwrap(),
            serde_json::json!([1, 2])
        );
        for source in [
            "[1]\n... x",
            "[1]\n...x",
            "[1]\nb: 2\n---\n[2]",
            "[1]\r... x",
            "[1]--- x",
            "[1] ---\n[2]",
            "{a: 1}...",
        ] {
            assert!(yaml_value(source).is_err(), "{source:?}");
        }
    }

    #[test]
    fn a_second_marker_after_the_first_makes_an_empty_first_document() {
        for source in ["---\n---", "---\n---\n", "# c\n---\n--- # c\n# d\n"] {
            assert_eq!(yaml_value(source).unwrap(), Value::Null, "{source:?}");
        }
        // What follows an empty first document is a second one: refused (#709),
        // not dropped.
        for source in [
            "---\n---\n[1]",
            "---\n--- [1]",
            "---\n---\na: 1",
            "# c\n---\n--- x",
        ] {
            assert!(yaml_value(source).is_err(), "{source:?}");
        }
        assert_eq!(yaml_value("---\n[1]").unwrap(), serde_json::json!([1]));
        // An indented `---` is not a marker, so it is not an empty document.
        for source in ["---\n  ---", "---\n  --- x", "---\n\t---"] {
            assert_ne!(yaml_value(source).unwrap(), Value::Null, "{source:?}");
        }
    }

    #[test]
    fn a_later_yaml_document_is_refused_not_dropped() {
        // `---` starts the next document and `...` ends this one: whatever follows
        // either is a later document, which the converter cannot return (#709).
        for source in [
            "[1]\n---\n[2]",
            "[1]\n---\nb: 2",
            "[1]\n...\nb: 2",
            "[1]\n# c\n---\n{x: [}",
            "[1]\n--- [2]",
            "[1]\n--- x",
            "[1]\r---\r[2]",
            "[1]\r\n---\r\n[2]",
            "[1]\r# c\r...\rb: 2",
        ] {
            let error = yaml_value(source).unwrap_err();
            assert!(
                !error.is_empty() && !error.starts_with("Invalid YAML"),
                "{source:?}: {error}"
            );
        }
    }

    #[test]
    fn a_toml_quoted_key_with_an_escaped_quote_is_unescaped() {
        let value = toml_value(r#""a\"b" = 1"#).unwrap();
        assert_eq!(
            value.as_object().unwrap().keys().collect::<Vec<_>>(),
            ["a\"b"]
        );
        let value = toml_value("[\"x\\ty\"]\nk = 1").unwrap();
        assert_eq!(value["x\ty"]["k"], 1);
        // literal keys keep their content raw
        let value = toml_value(r"'a\b' = 1").unwrap();
        assert_eq!(value[r"a\b"], 1);
    }

    #[test]
    fn deeply_nested_toml_keys_are_an_error() {
        on_wasm_sized_stack(|| {
            let path = vec!["a"; DEEP].join(".");
            for source in [
                format!("{path} = 1"),
                format!("[{path}]"),
                format!("[[{path}]]"),
                format!("a = {{ {path} = 1 }}"),
            ] {
                let error = toml_value(&source).unwrap_err();
                assert!(error.to_lowercase().contains("deep"), "{error}");
            }
            // a header and a dotted key that are each under the limit, but not together
            let half = vec!["a"; 100].join(".");
            let error = toml_value(&format!("[{half}]\n{half} = 1")).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
            let ok = vec!["a"; 100].join(".");
            assert!(toml_value(&format!("{ok} = 1")).is_ok());
            assert!(toml_value(&format!("[{ok}]\nb = 1")).is_ok());
        });
    }

    #[test]
    fn deeply_mixed_yaml_block_and_flow_nesting_is_an_error() {
        on_wasm_sized_stack(|| {
            let levels = 100;
            let mut source = String::new();
            for level in 0..levels {
                source.push_str(&" ".repeat(level));
                source.push_str("a:\n");
            }
            source.push_str(&" ".repeat(levels));
            source.push_str("k: ");
            source.push_str(&"[".repeat(levels));
            source.push('1');
            source.push_str(&"]".repeat(levels));
            let error = yaml_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");

            let mut source = String::new();
            for level in 0..levels {
                source.push_str(&" ".repeat(level));
                source.push_str("a:\n");
            }
            source.push_str(&" ".repeat(levels));
            source.push_str("k: ");
            source.push_str(&"{a: ".repeat(levels));
            source.push('1');
            source.push_str(&"}".repeat(levels));
            let error = yaml_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");

            // a few of each is fine
            assert!(yaml_value("a:\n  b:\n    c: [[1], {d: 2}]").is_ok());
        });
    }

    #[test]
    fn toml_unicode_escapes_need_exact_hex_digits_and_a_scalar_value() {
        let ok = |s: &str| toml_value(s).unwrap();
        assert_eq!(ok(r#"a = "\u00e9""#)["a"], "é");
        assert_eq!(ok(r#"a = "\U0001F600""#)["a"], "😀");
        for bad in [
            r#"a = "\u""#,
            r#"a = "\u12""#,
            r#"a = "\u+123""#,
            r#"a = "\u-123""#,
            r#"a = "\u\n123""#,
            r#"a = "\uD800""#,
            r#"a = "\U00110000""#,
            r#"a = "\U0000123""#,
            r#"a = "\u12 4""#,
        ] {
            assert!(toml_value(bad).is_err(), "{bad:?} should be an error");
        }
    }

    // -- review round 2 --

    #[test]
    fn an_empty_first_yaml_document_before_a_flow_collection_is_not_read_as_the_second() {
        // The second document is refused, not returned in place of the first and
        // not dropped (#709).
        assert!(yaml_value("---\n---\n[1]").is_err());
        assert!(yaml_value("# c\n---\n---\n{a: 1}").is_err());
        // a single start marker still leads into the document
        assert_eq!(yaml_value("# c\n---\n[1]").unwrap(), serde_json::json!([1]));
    }

    #[test]
    fn triple_quoted_toml_strings_inside_arrays_and_inline_tables_split_correctly() {
        let ok = |s: &str| toml_value(s).unwrap_or_else(|e| panic!("{s:?}: {e}"));
        assert_eq!(
            ok("a = [\"\"\"x\"\"\", 1]")["a"],
            serde_json::json!(["x", 1])
        );
        assert_eq!(
            ok("a = [\"\"\"x\"\"\"\", 1]")["a"],
            serde_json::json!(["x\"", 1])
        );
        assert_eq!(
            ok("a = [\"\"\"p\"q,r\"\"\", 1]")["a"],
            serde_json::json!(["p\"q,r", 1])
        );
        assert_eq!(
            ok("a = ['''p'q,r''', 1]")["a"],
            serde_json::json!(["p'q,r", 1])
        );
        assert_eq!(
            ok("a = { x = \"\"\"p\"q,r\"\"\", y = 1 }")["a"],
            serde_json::json!({"x": "p\"q,r", "y": 1})
        );
        assert_eq!(
            ok("a = { x = '''p'q,r''', y = 1 }")["a"],
            serde_json::json!({"x": "p'q,r", "y": 1})
        );
        assert_eq!(ok("a = [\"\"\"\"\"\", 1]")["a"], serde_json::json!(["", 1]));
    }

    #[test]
    fn the_full_valid_schema_parses_and_its_service_body_is_reached() {
        for source in VALID_SCHEMAS {
            assert_eq!(schema_error(source), None, "{source}");
        }
        // a cut inside the service body is an error, so the prefix test above
        // exercises the body instead of stopping earlier
        let source = VALID_SCHEMAS[0];
        let service = source.find("service Greeter").unwrap();
        for end in [
            "service Greeter {\n  rpc Hello (Per",
            "service Greeter {\n  rpc Hello (Person) returns (Person)",
        ] {
            let cut = service + end.len();
            assert!(
                schema_error(source.get(..cut).unwrap_or_default()).is_some(),
                "{end:?}"
            );
        }
    }

    #[test]
    fn the_worst_case_yaml_sequence_item_nesting_stays_bounded() {
        // each `- key:` item opens a sequence and a mapping, so 128 items make
        // 256 containers: twice the limit, far below the stack's reach
        on_wasm_sized_stack(|| {
            let mut source = String::new();
            for level in 0..128 {
                source.push_str(&" ".repeat(level * 4));
                source.push_str("- key:\n");
            }
            drop(yaml_value(&source));
            let mut source = String::new();
            for level in 0..DEEP_INDENTED {
                source.push_str(&" ".repeat(level * 4));
                source.push_str("- key:\n");
            }
            let error = yaml_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
        });
    }

    #[test]
    fn the_worst_case_toml_array_table_nesting_stays_bounded() {
        on_wasm_sized_stack(|| {
            let source = format!("[[a]]\nb = {}1{}", "[".repeat(127), "]".repeat(127));
            drop(toml_value(&source));
            let source = format!("[[a]]\nb = {}1{}", "[".repeat(DEEP), "]".repeat(DEEP));
            let error = toml_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
        });
    }
}
