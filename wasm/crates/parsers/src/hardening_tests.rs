//! Regression tests for issue #329: traps on truncated / deeply nested input,
//! unbounded indent, silently wrong base64, and silently dropped text.
//!
//! The wasm-bindgen entry points build a `JsError` on failure, which cannot be
//! constructed natively, so the tests go through the plain-`String` inner
//! functions (or the entry points that report errors in their JSON payload).

use super::*;

/// The wasm stack is 1 MiB by default; running the deep-nesting cases on a
/// thread of the same size proves the depth limit is reached before it.
fn on_wasm_sized_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

const DEEP: usize = 10_000;
/// Depth for indented block fixtures, whose size grows with the square of the
/// depth: well past the 128-level limit (and twice it) while staying a few MB.
const DEEP_INDENTED: usize = 2_000;

fn schema_error(source: &str) -> Option<String> {
    let json = parse_protobuf_schema(source).ok()?;
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    if value["success"] == true {
        None
    } else {
        Some(value["error"].as_str().unwrap_or_default().to_string())
    }
}

fn codec_error(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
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
            let prefix = &source[..cut];
            for (what, call) in [("parse", 0), ("encode", 1), ("decode", 2)] {
                let outcome = std::panic::catch_unwind(|| match call {
                    0 => {
                        let _ = parse_protobuf_schema(prefix);
                    }
                    1 => {
                        let _ = encode_protobuf(prefix, "Person", "{}", "hex");
                    }
                    _ => {
                        let _ = decode_protobuf(prefix, "Person", "0a00", "hex");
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
            let error = yaml::parser::yaml_to_value(&source).unwrap_err();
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
            let error = yaml::parser::yaml_to_value(&source).unwrap_err();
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
            let error = toml_parser::parser::toml_to_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
        }
    });
}

#[test]
fn deeply_nested_xml_is_an_error() {
    on_wasm_sized_stack(|| {
        let source = format!("{}x{}", "<a>".repeat(DEEP), "</a>".repeat(DEEP));
        let error = xml::parser::xml_to_json(&source).unwrap_err();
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
        let hex: String = payload.iter().map(|b| format!("{b:02x}")).collect();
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
        assert!(yaml::parser::yaml_to_value(&flow).is_ok());
        let toml = format!("a = {}1{}", "[".repeat(depth), "]".repeat(depth));
        assert!(toml_parser::parser::toml_to_value(&toml).is_ok());
        let xml = format!("{}x{}", "<a>".repeat(depth), "</a>".repeat(depth));
        assert!(xml::parser::xml_to_json(&xml).is_ok());
        let proto = format!("{}{}", "message A { ".repeat(depth), "} ".repeat(depth));
        let parsed = parse_protobuf_schema(&proto).ok().unwrap();
        assert!(parsed.contains("\"success\":true"), "{parsed}");
    });
}

// -- 3. YAML indent --

#[test]
fn a_huge_yaml_indent_is_an_error() {
    assert!(yaml_to_json_inner("a: 1", u32::MAX).is_err());
    assert!(format_yaml_inner("a: 1", u32::MAX, false).is_err());
}

#[test]
fn a_normal_yaml_indent_still_works() {
    assert_eq!(yaml_to_json_inner("a: 1", 2).unwrap(), "{\n  \"a\": 1\n}");
    assert_eq!(yaml_to_json_inner("a: 1", 0).unwrap(), "{\n\"a\": 1\n}");
    assert!(format_yaml_inner("a:\n  b: 1", 4, false).is_ok());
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
    // unpadded input was accepted before and stays accepted
    assert_eq!(base64_decode("QUJD").unwrap(), b"ABC");
    assert_eq!(base64_decode("QUI=").unwrap(), b"AB");
    assert_eq!(base64_decode("QUI").unwrap(), b"AB");
}

// -- 5. silently dropped text --

#[test]
fn a_toml_string_keeps_its_escaped_quote() {
    let value = toml_parser::parser::toml_to_value(r#"a = "x\"y""#).unwrap();
    assert_eq!(value["a"], "x\"y");
}

#[test]
fn a_toml_string_ending_in_an_escaped_backslash_ends_there() {
    let value = toml_parser::parser::toml_to_value(r#"a = "x\\""#).unwrap();
    assert_eq!(value["a"], "x\\");
    let value = toml_parser::parser::toml_to_value(r#"a = "\\n""#).unwrap();
    assert_eq!(value["a"], "\\n");
}

#[test]
fn a_toml_string_in_an_array_keeps_its_escaped_quote() {
    let value = toml_parser::parser::toml_to_value(r#"a = ["x\"y", "z"]"#).unwrap();
    assert_eq!(value["a"][0], "x\"y");
    assert_eq!(value["a"][1], "z");
}

#[test]
fn text_after_a_toml_string_is_an_error_not_dropped() {
    assert!(toml_parser::parser::toml_to_value(r#"a = "x" junk"#).is_err());
    assert!(toml_parser::parser::toml_to_value("a = 'x' junk").is_err());
    let value = toml_parser::parser::toml_to_value("a = \"x\" # note").unwrap();
    assert_eq!(value["a"], "x");
}

#[test]
fn a_yaml_document_starting_with_a_flow_collection_rejects_trailing_text() {
    assert!(yaml::parser::yaml_to_value("[1] dropped").is_err());
    assert!(yaml::parser::yaml_to_value("{a: 1} dropped").is_err());
    assert!(yaml::parser::yaml_to_value("[1]\nb: 2").is_err());
}

#[test]
fn a_yaml_flow_collection_may_be_followed_by_a_comment() {
    assert_eq!(
        yaml::parser::yaml_to_value("[1] # one").unwrap(),
        serde_json::json!([1])
    );
    assert_eq!(
        yaml::parser::yaml_to_value("[1,\n 2]\n# end").unwrap(),
        serde_json::json!([1, 2])
    );
}

// -- adjacent slicing traps found while reading the same parsers --

#[test]
fn a_lone_quote_is_not_a_trap() {
    assert!(yaml::parser::yaml_to_value("a: \"").is_ok());
    assert!(yaml::parser::yaml_to_value("- '").is_ok());
    assert!(toml_parser::parser::toml_to_value("[\"]\na = 1").is_ok());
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
        let value = toml_parser::parser::toml_to_value(source)
            .unwrap_or_else(|e| panic!("{source:?}: {e}"));
        assert_eq!(value["a"], expected, "{source:?}");
    }
    assert!(toml_parser::parser::toml_to_value("a = \"\"\"\"\"\" junk").is_err());
    assert!(toml_parser::parser::toml_to_value("a = '''x'' junk").is_err());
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
        let result = yaml::parser::yaml_to_value(source);
        assert!(result.is_ok(), "{source:?}: {result:?}");
    }
    assert_eq!(
        yaml::parser::yaml_to_value("[1, 2]\n...").unwrap(),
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
        assert!(yaml::parser::yaml_to_value(source).is_err(), "{source:?}");
    }
}

#[test]
fn a_second_marker_after_the_first_makes_an_empty_first_document() {
    for source in ["---\n---", "---\n---\n", "# c\n---\n--- # c\n# d\n"] {
        assert_eq!(
            yaml::parser::yaml_to_value(source).unwrap(),
            serde_json::Value::Null,
            "{source:?}"
        );
    }
    // What follows an empty first document is a second one: refused (#709),
    // not dropped.
    for source in [
        "---\n---\n[1]",
        "---\n--- [1]",
        "---\n---\na: 1",
        "# c\n---\n--- x",
    ] {
        assert!(yaml::parser::yaml_to_value(source).is_err(), "{source:?}");
    }
    assert_eq!(
        yaml::parser::yaml_to_value("---\n[1]").unwrap(),
        serde_json::json!([1])
    );
    // An indented `---` is not a marker, so it is not an empty document.
    for source in ["---\n  ---", "---\n  --- x", "---\n\t---"] {
        assert_ne!(
            yaml::parser::yaml_to_value(source).unwrap(),
            serde_json::Value::Null,
            "{source:?}"
        );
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
        let error = yaml::parser::yaml_to_value(source).unwrap_err();
        assert!(!error.is_empty() && !error.starts_with("Invalid YAML"), "{source:?}: {error}");
    }
}

mod peak {
    //! Counts the bytes live on the calling thread and the most it ever held.
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    pub struct Counting;

    thread_local! {
        static LIVE: Cell<usize> = const { Cell::new(0) };
        static PEAK: Cell<usize> = const { Cell::new(0) };
    }

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            note(layout.size() as isize);
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            note(-(layout.size() as isize));
            unsafe { System.dealloc(ptr, layout) }
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            note(new_size as isize - layout.size() as isize);
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    fn note(delta: isize) {
        let _ = LIVE.try_with(|live| {
            let now = (live.get() as isize + delta).max(0) as usize;
            live.set(now);
            let _ = PEAK.try_with(|peak| peak.set(peak.get().max(now)));
        });
    }

    /// The most extra memory `f` held at once, on this thread.
    pub fn of<T>(f: impl FnOnce() -> T) -> (T, usize) {
        let base = LIVE.with(Cell::get);
        PEAK.with(|peak| peak.set(base));
        let out = f();
        (out, PEAK.with(Cell::get) - base)
    }
}

#[global_allocator]
static COUNTING: peak::Counting = peak::Counting;

#[test]
fn base64_decoding_does_not_buffer_four_bytes_per_character() {
    // 12 MiB of input decodes to 9 MiB. The only big allocation is the output;
    // a per-character scratch buffer of u32 would add 48 MiB.
    let input = "QUJD".repeat(3 * 1024 * 1024);
    let (bytes, extra) = peak::of(|| base64_decode(&input).unwrap());
    assert_eq!(bytes.len(), 9 * 1024 * 1024);
    assert_eq!(&bytes[..6], b"ABCABC");
    assert!(
        extra <= bytes.len() + 4096,
        "peak extra memory was {extra} bytes for a {} byte output",
        bytes.len()
    );
}

#[test]
fn a_toml_quoted_key_with_an_escaped_quote_is_unescaped() {
    let value = toml_parser::parser::toml_to_value(r#""a\"b" = 1"#).unwrap();
    assert_eq!(
        value.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["a\"b"]
    );
    let value = toml_parser::parser::toml_to_value("[\"x\\ty\"]\nk = 1").unwrap();
    assert_eq!(value["x\ty"]["k"], 1);
    // literal keys keep their content raw
    let value = toml_parser::parser::toml_to_value(r"'a\b' = 1").unwrap();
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
            let error = toml_parser::parser::toml_to_value(&source).unwrap_err();
            assert!(error.to_lowercase().contains("deep"), "{error}");
        }
        // a header and a dotted key that are each under the limit, but not together
        let half = vec!["a"; 100].join(".");
        let error =
            toml_parser::parser::toml_to_value(&format!("[{half}]\n{half} = 1")).unwrap_err();
        assert!(error.to_lowercase().contains("deep"), "{error}");
        let ok = vec!["a"; 100].join(".");
        assert!(toml_parser::parser::toml_to_value(&format!("{ok} = 1")).is_ok());
        assert!(toml_parser::parser::toml_to_value(&format!("[{ok}]\nb = 1")).is_ok());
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
        source.push_str(&format!("k: {}1{}", "[".repeat(levels), "]".repeat(levels)));
        let error = yaml::parser::yaml_to_value(&source).unwrap_err();
        assert!(error.to_lowercase().contains("deep"), "{error}");

        let mut source = String::new();
        for level in 0..levels {
            source.push_str(&" ".repeat(level));
            source.push_str("a:\n");
        }
        source.push_str(&" ".repeat(levels));
        source.push_str(&format!(
            "k: {}1{}",
            "{a: ".repeat(levels),
            "}".repeat(levels)
        ));
        let error = yaml::parser::yaml_to_value(&source).unwrap_err();
        assert!(error.to_lowercase().contains("deep"), "{error}");

        // a few of each is fine
        assert!(yaml::parser::yaml_to_value("a:\n  b:\n    c: [[1], {d: 2}]").is_ok());
    });
}

#[test]
fn base64_padding_must_match_the_final_group() {
    for ok in ["Cg==", "CgA=", "Cg", "CgA", "CgAB", "QUJD"] {
        assert!(base64_decode(ok).is_ok(), "{ok:?}");
    }
    for bad in [
        "CgA==", "Cg=", "CgAB=", "CgAB==", "C=", "C==", "=", "==", "Cg===",
    ] {
        assert!(base64_decode(bad).is_err(), "{bad:?}");
    }
    assert_eq!(
        base64_decode("CgA=").unwrap(),
        base64_decode("CgA").unwrap()
    );
}

#[test]
fn toml_unicode_escapes_need_exact_hex_digits_and_a_scalar_value() {
    let ok = |s: &str| toml_parser::parser::toml_to_value(s).unwrap();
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
        assert!(
            toml_parser::parser::toml_to_value(bad).is_err(),
            "{bad:?} should be an error"
        );
    }
}

// -- review round 2 --

#[test]
fn an_empty_first_yaml_document_before_a_flow_collection_is_not_read_as_the_second() {
    // The second document is refused, not returned in place of the first and
    // not dropped (#709).
    assert!(yaml::parser::yaml_to_value("---\n---\n[1]").is_err());
    assert!(yaml::parser::yaml_to_value("# c\n---\n---\n{a: 1}").is_err());
    // a single start marker still leads into the document
    assert_eq!(
        yaml::parser::yaml_to_value("# c\n---\n[1]").unwrap(),
        serde_json::json!([1])
    );
}

#[test]
fn triple_quoted_toml_strings_inside_arrays_and_inline_tables_split_correctly() {
    let ok =
        |s: &str| toml_parser::parser::toml_to_value(s).unwrap_or_else(|e| panic!("{s:?}: {e}"));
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
        assert!(schema_error(&source[..cut]).is_some(), "{end:?}");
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
        let _ = yaml::parser::yaml_to_value(&source);
        let mut source = String::new();
        for level in 0..DEEP_INDENTED {
            source.push_str(&" ".repeat(level * 4));
            source.push_str("- key:\n");
        }
        let error = yaml::parser::yaml_to_value(&source).unwrap_err();
        assert!(error.to_lowercase().contains("deep"), "{error}");
    });
}

#[test]
fn the_worst_case_toml_array_table_nesting_stays_bounded() {
    on_wasm_sized_stack(|| {
        let source = format!("[[a]]\nb = {}1{}", "[".repeat(127), "]".repeat(127));
        let _ = toml_parser::parser::toml_to_value(&source);
        let source = format!("[[a]]\nb = {}1{}", "[".repeat(DEEP), "]".repeat(DEEP));
        let error = toml_parser::parser::toml_to_value(&source).unwrap_err();
        assert!(error.to_lowercase().contains("deep"), "{error}");
    });
}

// -- 12. the JSON the converters write is bounded --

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
    assert_eq!(xml_to_json_inner(&xml), Err(TOO_LARGE.to_string()));
}

#[test]
fn a_leaf_heavy_deep_xml_document_under_the_limit_still_converts() {
    let xml = deep_leaf_xml(1_000);
    let json = xml_to_json_inner(&xml).unwrap();
    let value = xml::parser::xml_to_json(&xml).unwrap();
    assert_eq!(json, serde_json::to_string_pretty(&value).unwrap());
    assert!(json.len() > 200_000);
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
    assert_eq!(yaml_to_json_inner(&yaml, 16), Err(TOO_LARGE.to_string()));
    assert!(yaml_to_json_inner("[1, 2]", 16).is_ok());
}

// -- #677: a sample follows a chain of messages no deeper than the limit --

/// `n` messages that each have a field of the next, and a last one with a number.
fn message_chain(n: usize) -> String {
    let messages: String = (0..n)
        .map(|i| format!("message M{i} {{ M{} a = 1; }}\n", i + 1))
        .collect();
    format!("{messages}message M{n} {{ int32 x = 1; }}")
}

/// The sample of `M0` of `source`, on a thread with a wasm module's stack.
fn sample_of_m0(source: String) -> Result<String, String> {
    on_wasm_sized_stack(move || {
        let parsed = parse_protobuf_schema(&source).unwrap_or_else(|_| unreachable!());
        let parsed: serde_json::Value = serde_json::from_str(&parsed).unwrap();
        let schema: proto_schema::types::ProtobufSchemaInfo =
            serde_json::from_value(parsed["schema"].clone()).unwrap();
        let message = schema.messages.iter().find(|m| m.name == "M0").unwrap();
        proto_schema::sample::generate_sample_json(message, &schema.messages, &schema.enums)
            .map(|value| limits::to_pretty(&value).unwrap())
    })
}

const TOO_DEEP: &str = "Nesting is too deep (more than 128 levels)";

#[test]
fn a_chain_of_128_messages_has_a_sample() {
    let sample = sample_of_m0(message_chain(128)).unwrap();
    assert_eq!(sample.matches("\"a\"").count(), 128);
    assert!(sample.contains("\"x\": 0"));
}

#[test]
fn a_chain_of_129_messages_is_an_error() {
    assert_eq!(sample_of_m0(message_chain(129)), Err(TOO_DEEP.to_string()));
}

#[test]
fn a_chain_far_past_the_limit_is_an_error_not_a_stack_overflow() {
    assert_eq!(
        sample_of_m0(message_chain(10_000)),
        Err(TOO_DEEP.to_string())
    );
}

// -- #709: YAML the subset reader cannot read is refused, not cut short --

fn formatted(source: &str) -> Result<String, String> {
    format_yaml_inner(source, 2, false)
}

fn as_json(source: &str) -> Result<serde_json::Value, String> {
    yaml_to_json_inner(source, 2).map(|json| serde_json::from_str(&json).unwrap())
}

/// An error from every entry point that reads YAML. The page prefixes it with
/// `Invalid YAML: ` itself (`narrateParseError`), so the reason must not.
fn assert_refused(source: &str, mentions: &str) {
    for result in [
        formatted(source).map(|_| ()),
        yaml_to_json_inner(source, 2).map(|_| ()),
        get_yaml_parse_error(source).map_or(Ok(()), Err),
    ] {
        let error = result.expect_err(source);
        assert!(!error.starts_with("Invalid YAML"), "{source:?}: {error}");
        assert!(error.contains(mentions), "{source:?}: {error}");
    }
}

#[test]
fn a_leading_document_start_marker_is_read() {
    for source in [
        "---\na: 1",
        "---\na: 1\n",
        "# c\n---\na: 1",
        "--- # c\na: 1",
    ] {
        assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
        assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
        assert_eq!(get_yaml_parse_error(source), None, "{source:?}");
    }
    assert_eq!(formatted("---\n- 1\n- 2").unwrap(), "- 1\n- 2\n");
    assert_eq!(formatted("---\nplain").unwrap(), "plain\n");
    assert_eq!(
        formatted("---\na:\n  b: 1\nc: 2").unwrap(),
        "a:\n  b: 1\nc: 2\n"
    );
}

#[test]
fn a_directive_before_the_document_start_marker_is_read() {
    for source in [
        "%YAML 1.2\n---\na: 1",
        "# c\n%YAML 1.2\n# d\n---\na: 1",
    ] {
        assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
        assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
    }
    assert_eq!(formatted("%YAML 1.2\n---\n[1, 2]").unwrap(), "- 1\n- 2\n");
}

#[test]
fn a_directive_without_a_document_start_marker_is_refused_not_dropped() {
    assert_refused("%YAML 1.2\na: 1", "%YAML 1.2");
}

#[test]
fn a_percent_key_is_still_a_key() {
    assert_eq!(as_json("%a: 1").unwrap(), serde_json::json!({"%a": 1}));
}

#[test]
fn a_bare_document_start_marker_is_an_empty_document() {
    assert_eq!(formatted("---").unwrap(), "null\n");
    assert_eq!(as_json("---").unwrap(), serde_json::Value::Null);
    assert_eq!(formatted("---\n# c").unwrap(), "null\n");
}

#[test]
fn a_second_document_is_refused() {
    for source in [
        "a: 1\n---\nb: 2",
        "---\na: 1\n---\nb: 2",
        "a: 1\n--- b",
        "- 1\n---\n- 2",
        "x\n---\ny",
        "---\n---\na: 1",
        "---\n--- a: 1",
        "---\n---\n[1]",
        "---\n--- [1]",
        "# c\n---\n---\n{a: 1}",
        "[1]\n---\n[2]",
        "[1]\n--- [2]",
        "[1]\n---\nb: 2",
    ] {
        assert_refused(source, "second document");
    }
}

#[test]
fn an_empty_trailing_document_loses_nothing() {
    assert_eq!(formatted("a: 1\n---").unwrap(), "a: 1\n");
    assert_eq!(formatted("a: 1\n---\n# c\n").unwrap(), "a: 1\n");
    assert_eq!(formatted("[1]\n---").unwrap(), "- 1\n");
}

#[test]
fn content_after_a_document_end_marker_is_refused() {
    for source in [
        "a: 1\n...\nb: 2",
        "a: 1\n...\n---\nb: 2",
        "---\na: 1\n...\n%YAML 1.2\n---\nb: 2",
        "[1]\n...\nb: 2",
        "[1]\r# c\r...\rb: 2",
    ] {
        assert_refused(source, "after the document end");
    }
}

#[test]
fn a_bare_trailing_document_end_marker_is_read() {
    for source in [
        "a: 1\n...",
        "a: 1\n...\n",
        "a: 1\n... # end\n# c\n",
        "---\na: 1\n...",
    ] {
        assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
        assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
    }
}

#[test]
fn an_over_indented_line_is_refused() {
    assert_refused("a: 1\n  b: 2", "b: 2");
    assert_refused("a:\n  b: 1\n    c: 2", "c: 2");
    assert_refused("a: x\n  continued", "continued");
    assert_refused("- 1\n  - 2", "- 2");
    assert_refused("---\na: 1\n  b: 2", "b: 2");
}

#[test]
fn an_anchored_block_value_is_refused_not_emptied() {
    assert_refused("a: &x\n  b: 1\nc: *x", "anchor");
    assert_refused("a: &x\n  - 1\nc: *x", "anchor");
    assert_refused("- &x\n  b: 1\n- *x", "anchor");
    assert_refused("a: !!map\n  b: 1", "tag");
    // An anchor on a scalar, or on nothing, is kept as it was.
    assert_eq!(formatted("a: &x 1\nb: *x").unwrap(), "a: &x 1\nb: *x\n");
    assert_eq!(formatted("a: &x\nb: *x").unwrap(), "a: &x\nb: *x\n");
}

#[test]
fn content_the_reader_stops_at_is_refused() {
    assert_refused("a: 1\n- 2", "- 2");
    assert_refused("- 1\na: 2", "a: 2");
}

#[test]
fn a_sequence_at_its_key_s_indent_is_read() {
    // `key:` then `- item` at the same indent is valid YAML, common in Kubernetes
    // manifests: it was cut short before #709, and must not be refused after it.
    assert_eq!(as_json("a:\n- 1\n- 2").unwrap(), serde_json::json!({"a": [1, 2]}));
    assert_eq!(
        as_json("containers:\n- name: x\n  image: y\nkind: Pod").unwrap(),
        serde_json::json!({"containers": [{"name": "x", "image": "y"}], "kind": "Pod"})
    );
    assert_eq!(
        as_json("spec:\n  ports:\n  - 80\n  - 443\n  host: h").unwrap(),
        serde_json::json!({"spec": {"ports": [80, 443], "host": "h"}})
    );
    assert_eq!(
        as_json("- name: x\n  ports:\n  - 80\n  - 81\n  tag: t\n- name: y").unwrap(),
        serde_json::json!([{"name": "x", "ports": [80, 81], "tag": "t"}, {"name": "y"}])
    );
    assert_eq!(formatted("a:\n- 1\nb: 2").unwrap(), "a:\n  - 1\nb: 2\n");
    assert_eq!(get_yaml_parse_error("a:\n- 1"), None);
}

#[test]
fn yaml_that_was_read_whole_is_unchanged() {
    assert_eq!(
        formatted("a:\n  b: 1\n  c: [1, 2]\nd:\n  - x\n  - y: 1\n    z: 2\n").unwrap(),
        "a:\n  b: 1\n  c:\n    - 1\n    - 2\nd:\n  - x\n  - y: 1\n    z: 2\n"
    );
    assert_eq!(
        formatted("a: |\n  one\n  two\nb: 1").unwrap(),
        "a: \"one\\ntwo\\n\"\nb: 1\n"
    );
    assert_eq!(formatted("a: ---").unwrap(), "a: ---\n");
    assert_eq!(formatted("a: 1\n# c\nb: 2").unwrap(), "a: 1\nb: 2\n");
}

#[test]
fn a_self_referencing_message_is_sampled_as_before() {
    let sample = sample_of_m0("message M0 { M0 a = 1; int32 x = 2; }".to_string()).unwrap();
    assert_eq!(sample, "{\n  \"a\": {},\n  \"x\": 0\n}");
}

#[test]
fn a_sequence_item_s_map_reads_block_scalars_and_flow_values() {
    // The GitHub Actions `- run: |` shape: on main the value was `"|"` and the
    // script was lost; after #709's refusals it was refused. It is read now.
    assert_eq!(
        as_json("- run: |\n    a\n    b\n  name: x").unwrap(),
        serde_json::json!([{"run": "a\nb\n", "name": "x"}])
    );
    assert_eq!(
        as_json("steps:\n  - name: x\n    run: >\n      a\n      b\n  - name: y").unwrap(),
        serde_json::json!({"steps": [{"name": "x", "run": "a b\n"}, {"name": "y"}]})
    );
    assert_eq!(
        as_json("- a: [1, 2]\n  b: {c: 3}").unwrap(),
        serde_json::json!([{"a": [1, 2], "b": {"c": 3}}])
    );
}

#[test]
fn an_empty_block_scalar_does_not_take_the_next_key() {
    assert_eq!(as_json("a: |\nb: 1").unwrap(), serde_json::json!({"a": "", "b": 1}));
    assert_eq!(as_json("a: |").unwrap(), serde_json::json!({"a": ""}));
    assert_eq!(
        as_json("- run: >\n  name: x").unwrap(),
        serde_json::json!([{"run": "", "name": "x"}])
    );
}

// -- Devin review on #733 --

fn emitted(json: serde_json::Value) -> String {
    yaml::emitter::value_to_yaml(&json, &yaml::emitter::EmitOptions::default())
}

#[test]
fn a_sequence_item_s_map_starts_where_its_first_key_does() {
    assert_eq!(
        as_json("-   run: |\n    name: demo").unwrap(),
        serde_json::json!([{"run": "", "name": "demo"}])
    );
    assert_eq!(
        as_json("-   a: 1\n    b: 2\n-   c: 3").unwrap(),
        serde_json::json!([{"a": 1, "b": 2}, {"c": 3}])
    );
}

#[test]
fn an_empty_collection_is_written_as_one() {
    assert_eq!(formatted("- args: []\n  env: {}").unwrap(), "- args: []\n  env: {}\n");
    assert_eq!(formatted("a: []\nb: {}").unwrap(), "a: []\nb: {}\n");
    assert_eq!(formatted("- []\n- {}").unwrap(), "- []\n- {}\n");
    assert_eq!(emitted(serde_json::json!({"a": [], "b": [{}], "c": {"d": []}})), "a: []\nb:\n  - {}\nc:\n  d: []\n");
    assert_eq!(emitted(serde_json::json!([])), "[]\n");
    assert_eq!(emitted(serde_json::json!({})), "{}\n");
}

#[test]
fn a_quoted_flow_scalar_keeps_its_commas_and_brackets() {
    assert_eq!(
        as_json("- args: [\"one,two\"]\n  env: {\"NAME\": demo, 'k,2': \"a}b\"}").unwrap(),
        serde_json::json!([{"args": ["one,two"], "env": {"NAME": "demo", "k,2": "a}b"}}])
    );
    assert_eq!(
        as_json("a: ['x, y', \"]\", \"q\\\"]\"]").unwrap(),
        serde_json::json!({"a": ["x, y", "]", "q\"]"]})
    );
}

#[test]
fn a_trailing_comma_in_a_flow_collection_adds_nothing() {
    assert_eq!(as_json("a: [hello,]").unwrap(), serde_json::json!({"a": ["hello"]}));
    assert_eq!(as_json("a: [hello, ]\nb: {c: 1, }").unwrap(), serde_json::json!({"a": ["hello"], "b": {"c": 1}}));
    assert_eq!(as_json("- args: [x,]").unwrap(), serde_json::json!([{"args": ["x"]}]));
}

#[test]
fn a_block_scalar_s_chomping_indicator_is_kept() {
    assert_eq!(
        as_json("a: |-\n  x\nb: >-\n  y\n  z\nc: |+\n  w\nd: |\n  v").unwrap(),
        serde_json::json!({"a": "x", "b": "y z", "c": "w\n", "d": "v"})
    );
    assert_eq!(
        as_json("- run: |-\n    echo hello\n  name: Demo").unwrap(),
        serde_json::json!([{"run": "echo hello", "name": "Demo"}])
    );
}

#[test]
fn text_after_a_flow_collection_is_refused_not_dropped() {
    assert_refused("- a: [1] ignored", "ignored");
    assert_refused("a: [1] ignored", "ignored");
    assert_refused("a: {b: 1} c", "c");
    assert_eq!(as_json("a: [1] # c").unwrap(), serde_json::json!({"a": [1]}));
}

#[test]
fn a_tag_directive_is_refused_not_dropped() {
    assert_refused("%TAG !e! tag:example.com,2000:\n---\na: !e!foo bar", "%TAG");
    assert_refused("%YAML 1.2\n%TAG ! tag:example.com,2000:\n---\na: 1", "%TAG");
}

// -- Devin review on #733, round 2 --

/// The formatter's output reads back as the value its source did.
fn assert_round_trips(source: &str) {
    let out = formatted(source).unwrap_or_else(|e| panic!("{source:?}: {e}"));
    assert_eq!(as_json(&out).unwrap_or_else(|e| panic!("{out:?}: {e}")), as_json(source).unwrap(), "{source:?} -> {out:?}");
}

#[test]
fn single_and_double_quotes_decode_differently() {
    assert_eq!(
        as_json(r#"a: {'a\n': 1, "a\n": 2}"#).unwrap(),
        serde_json::json!({"a": {"a\\n": 1, "a\n": 2}})
    );
    assert_eq!(
        as_json(r#"a: ['it''s, ok', 'x\ty', "q\\n"]"#).unwrap(),
        serde_json::json!({"a": ["it's, ok", "x\\ty", "q\\n"]})
    );
    assert_eq!(as_json(r#"'k''s': 1"#).unwrap(), serde_json::json!({"k's": 1}));
    assert_eq!(as_json(r#""a\"b": 1"#).unwrap(), serde_json::json!({"a\"b": 1}));
    assert_eq!(as_json(r#""line\nbreak": 1"#).unwrap(), serde_json::json!({"line\nbreak": 1}));
}

#[test]
fn a_string_that_would_read_as_something_else_is_quoted() {
    for source in [
        r#"["[one,two]"]"#,
        r#"a: "{x}""#,
        r#"a: "- x""#,
        r#"a: "|""#,
        r#"a: "'q""#,
        r#"a: "%x""#,
        r#"a: "@x""#,
        r#"a: " lead""#,
        r#"a: "trail ""#,
        "a: \"x\\ry\"",
    ] {
        assert_round_trips(source);
    }
}

#[test]
fn a_key_that_would_read_as_something_else_is_quoted() {
    let value = serde_json::json!({"true": 1, "True": 2, "1": 3, "null": 4, "line\nbreak": 5, "q\"k": 6});
    let yaml = emitted(value.clone());
    assert_eq!(as_json(&yaml).unwrap(), value, "{yaml}");
    assert_round_trips(r#"{"true": 1, "True": 2}"#);
}

#[test]
fn a_flow_collection_or_block_scalar_after_a_dash_is_read() {
    assert_eq!(as_json("- []\n- {}\n- [1, x]\n- {a: 1}").unwrap(), serde_json::json!([[], {}, [1, "x"], {"a": 1}]));
    assert_eq!(as_json("- |\n  a\n  b\n- x").unwrap(), serde_json::json!(["a\nb\n", "x"]));
    let value = serde_json::json!([[], {}, {"a": []}]);
    assert_eq!(as_json(&emitted(value.clone())).unwrap(), value);
}

#[test]
fn a_block_scalar_keeps_its_comment_and_blank_lines() {
    assert_eq!(
        as_json("- run: |\n    #!/bin/sh\n    echo a # not a comment\n\n    echo b\n  name: x").unwrap(),
        serde_json::json!([{"run": "#!/bin/sh\necho a # not a comment\n\necho b\n", "name": "x"}])
    );
    assert_eq!(
        as_json("a: |+\n  x\n\n\nb: >\n  p\n  q\n\n  r\nc: |-\n  s\n\n").unwrap(),
        serde_json::json!({"a": "x\n\n\n", "b": "p q\nr\n", "c": "s"})
    );
    // `#` lines outside a block scalar are still comments.
    assert_eq!(as_json("a: |\n  x\n# c\nb: 1").unwrap(), serde_json::json!({"a": "x\n", "b": 1}));
}

#[test]
fn bare_carriage_returns_end_lines() {
    assert_refused("a: 1\r---\rb: 2", "second document");
    assert_refused("%YAML 1.2\r%TAG ! tag:x:\r---\ra: 1", "%TAG");
    assert_eq!(as_json("a: 1\rb: 2").unwrap(), serde_json::json!({"a": 1, "b": 2}));
}

// -- Devin review on #733, round 3 --

#[test]
fn a_plain_scalar_is_not_read_as_quoted() {
    assert_eq!(
        as_json("a: 11\nb: level\nc: [11, level, 'q']\nd: xyzx").unwrap(),
        serde_json::json!({"a": 11, "b": "level", "c": [11, "level", "q"], "d": "xyzx"})
    );
    assert_eq!(as_json("11: a\nlevel: b").unwrap(), serde_json::json!({"11": "a", "level": "b"}));
}

#[test]
fn a_multibyte_space_in_a_block_scalar_is_text_not_indent() {
    assert_eq!(
        as_json("a: |\n  \u{a0}first\n   \u{a0}#second\nb: 1").unwrap(),
        serde_json::json!({"a": "\u{a0}first\n \u{a0}#second\n", "b": 1})
    );
}

#[test]
fn a_folded_scalar_keeps_the_breaks_around_a_more_indented_line() {
    assert_eq!(
        as_json("- >\n  hello\n    indented\n  world").unwrap(),
        serde_json::json!(["hello\n  indented\nworld"])
    );
    assert_eq!(as_json("a: >\n  p\n\n    q\n  r").unwrap(), serde_json::json!({"a": "p\n\n  q\nr"}));
}

#[test]
fn a_literal_scalar_keeps_trailing_spaces_and_final_blank_lines() {
    assert_eq!(as_json("- |\n  hello  \n- world").unwrap(), serde_json::json!(["hello  \n", "world"]));
    assert_eq!(as_json("a: |\n  end  ").unwrap(), serde_json::json!({"a": "end  "}));
    assert_eq!(as_json("a: |+\n  x\n\n\n").unwrap(), serde_json::json!({"a": "x\n\n\n"}));
}

#[test]
fn a_comment_below_a_block_scalar_s_text_is_a_comment() {
    assert_eq!(as_json("a: |\n    x\n  # comment\nb: 1").unwrap(), serde_json::json!({"a": "x\n", "b": 1}));
}

#[test]
fn a_document_marker_string_is_quoted() {
    for value in ["---", "...", "--- x", "... y"] {
        let json = serde_json::json!(value);
        assert_eq!(as_json(&emitted(json.clone())).unwrap(), json, "{value}");
        let json = serde_json::json!([value]);
        assert_eq!(as_json(&emitted(json.clone())).unwrap(), json, "{value}");
    }
}

#[test]
fn only_yaml_and_tag_lines_are_directives() {
    assert_eq!(as_json("%a: 1\n---").unwrap(), serde_json::json!({"%a": 1}));
}

/// Real files, each read as PyYAML 6 reads it (YAML 1.2's `on` is a string, not
/// 1.1's `true`), and the formatter's output read back as the same value.
#[test]
fn real_world_documents_read_as_a_yaml_library_reads_them() {
    let cases: [(&str, &str); 2] = [
        (r###"apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
  labels:
    app: web
    tier: "frontend"
spec:
  replicas: 3
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
      - name: web
        image: nginx:1.25
        ports:
        - containerPort: 80
          protocol: TCP
        env:
        - name: MODE
          value: production
        - name: EMPTY
          value: ""
        args: ["--port", "80", "--verbose"]
        resources: {}
"###, r###"{"apiVersion": "apps/v1", "kind": "Deployment", "metadata": {"name": "web", "labels": {"app": "web", "tier": "frontend"}}, "spec": {"replicas": 3, "selector": {"matchLabels": {"app": "web"}}, "template": {"metadata": {"labels": {"app": "web"}}, "spec": {"containers": [{"name": "web", "image": "nginx:1.25", "ports": [{"containerPort": 80, "protocol": "TCP"}], "env": [{"name": "MODE", "value": "production"}, {"name": "EMPTY", "value": ""}], "args": ["--port", "80", "--verbose"], "resources": {}}]}}}}"###),
        (r###"name: CI
on:
  push:
    branches: [main]
  pull_request:
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install
        run: |
          #!/bin/sh
          set -e
          # install deps
          npm ci

          npm test -- --coverage
      - name: Folded
        run: >
          echo one
          echo two
      - name: Strip
        run: |-
          echo stripped
        env:
          TOKEN: ${{ secrets.TOKEN }}
"###, r###"{"name": "CI", "on": {"push": {"branches": ["main"]}, "pull_request": null}, "jobs": {"build": {"runs-on": "ubuntu-latest", "steps": [{"uses": "actions/checkout@v4"}, {"name": "Install", "run": "#!/bin/sh\nset -e\n# install deps\nnpm ci\n\nnpm test -- --coverage\n"}, {"name": "Folded", "run": "echo one echo two\n"}, {"name": "Strip", "run": "echo stripped", "env": {"TOKEN": "${{ secrets.TOKEN }}"}}]}}}"###),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(as_json(source).unwrap(), expected, "{source}");
        assert_round_trips(source);
    }
}

// -- Devin review on #733, round 4 --

#[test]
fn an_unterminated_blank_last_line_adds_no_line_break() {
    assert_eq!(as_json("a: |+\n  hello\n  ").unwrap(), serde_json::json!({"a": "hello\n"}));
    assert_eq!(as_json("a: >+\n  hello\n  ").unwrap(), serde_json::json!({"a": "hello\n"}));
    assert_eq!(as_json("a: |+\n  hello\n\n").unwrap(), serde_json::json!({"a": "hello\n\n"}));
}

#[test]
fn a_reserved_directive_before_the_document_start_is_skipped() {
    assert_eq!(as_json("%YAML 1.2\n%FOO example\n---\na: 1").unwrap(), serde_json::json!({"a": 1}));
    assert_eq!(as_json("%FOO bar baz\n---\na: 1").unwrap(), serde_json::json!({"a": 1}));
    assert_eq!(as_json("%a: 1\n---").unwrap(), serde_json::json!({"%a": 1}));
    assert_refused("%FOO x\n%TAG ! tag:x:\n---\na: 1", "%TAG");
}

#[test]
fn an_empty_first_key_in_a_list_item_does_not_take_its_siblings() {
    assert_eq!(as_json("- a:\n  b: 1").unwrap(), serde_json::json!([{"a": null, "b": 1}]));
    assert_eq!(as_json("- a:\n    b: 1\n  c: 2").unwrap(), serde_json::json!([{"a": {"b": 1}, "c": 2}]));
    assert_eq!(as_json("- a:\n  - 1\n  b: 2").unwrap(), serde_json::json!([{"a": [1], "b": 2}]));
}

// -- Devin review on #733, round 5 --

#[test]
fn an_anchor_on_a_list_item_maps_value_is_refused_not_flattened() {
    assert_refused("- a: &x\n    b: 1", "anchor on a block collection");
    assert_refused("- k: 1\n  a: &x\n    b: 1", "anchor on a block collection");
    assert_refused("- a: 1\n    b: 2", "unexpected indentation");
}

#[test]
fn a_comment_after_a_block_scalar_header_is_read() {
    assert_eq!(
        as_json("a: |- # details\n  text\nb: 1").unwrap(),
        serde_json::json!({"a": "text", "b": 1})
    );
    assert_eq!(as_json("- |+ # c\n  t\n").unwrap(), serde_json::json!(["t\n"]));
    assert_eq!(as_json("- a: |  # c\n    t\n").unwrap(), serde_json::json!([{"a": "t\n"}]));
    // `x |` is not a block scalar header, and ` # y` is a comment (#761).
    assert_eq!(as_json("a: x | # y").unwrap(), serde_json::json!({"a": "x |"}));
}

#[test]
fn a_whitespace_only_line_in_a_block_scalar_keeps_its_text() {
    assert_eq!(as_json("a: |\n  x\n   \n  y\n").unwrap(), serde_json::json!({"a": "x\n \ny\n"}));
    assert_eq!(as_json("a: |\n  x\n    \n").unwrap(), serde_json::json!({"a": "x\n  \n"}));
    assert_eq!(
        as_json("a: |\n  x\n  \u{a0}\n  y\n").unwrap(),
        serde_json::json!({"a": "x\n\u{a0}\ny\n"})
    );
}

#[test]
fn a_keep_scalar_of_only_blank_lines_keeps_them() {
    assert_eq!(as_json("a: |+\n\n\nb: 1\n").unwrap(), serde_json::json!({"a": "\n\n", "b": 1}));
    assert_eq!(as_json("a: >+\n\n\nb: 1\n").unwrap(), serde_json::json!({"a": "\n\n", "b": 1}));
    assert_eq!(as_json("a: |\n\n\nb: 1\n").unwrap(), serde_json::json!({"a": "", "b": 1}));
}

#[test]
fn a_reserved_directive_named_like_tag_is_skipped() {
    assert_eq!(as_json("%TAGGED x\n---\na: 1\n").unwrap(), serde_json::json!({"a": 1}));
}

// -- Devin review on #733, round 6 --

#[test]
fn a_quoted_value_that_reads_like_a_header_and_comment_is_kept_whole() {
    assert_eq!(as_json("a: \"x: | #y\"").unwrap(), serde_json::json!({"a": "x: | #y"}));
    assert_eq!(as_json("a: 'k: | # c'\nb: 1").unwrap(), serde_json::json!({"a": "k: | # c", "b": 1}));
    assert_eq!(as_json("\"k #\": | # c\n  t\n").unwrap(), serde_json::json!({"k #": "t\n"}));
    assert_eq!(as_json("a: [\"x: | # y\"]").unwrap(), serde_json::json!({"a": ["x: | # y"]}));
    assert_eq!(as_json("- \"k: | # c\"").unwrap(), serde_json::json!(["k: | # c"]));
    assert_eq!(as_json("label: \"Status: | # pending\"").unwrap(), serde_json::json!({"label": "Status: | # pending"}));
}

#[test]
fn a_long_line_of_hashes_is_read_in_linear_time() {
    let line = format!("k:\n{}a: {}", " ".repeat(100_000), "x #".repeat(80_000));
    let started = std::time::Instant::now();
    let _ = as_json(&line);
    assert!(started.elapsed() < std::time::Duration::from_secs(2), "{:?}", started.elapsed());
}

#[test]
fn a_block_scalar_at_the_end_without_a_line_break_has_none() {
    let cases = [
        ("a: |\n  text", r#"{"a": "text"}"#),
        ("a: >\n  one\n  two", r#"{"a": "one two"}"#),
        ("a: |+\n  text", r#"{"a": "text"}"#),
        ("a: |-\n  text", r#"{"a": "text"}"#),
        ("- run: |\n    echo 1", r#"[{"run": "echo 1"}]"#),
        ("a: |\n  x\n   \n  y", r#"{"a": "x\n \ny"}"#),
        ("a: |\n  text\nb: 1", r#"{"a": "text\n", "b": 1}"#),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
        assert_round_trips(source);
    }
}

#[test]
fn an_unterminated_last_line_keeps_its_spaces_past_the_indent() {
    let cases = [
        ("a: |\n  x\n    ", r#"{"a": "x\n  "}"#),
        ("a: |\n  x\n  ", r#"{"a": "x\n"}"#),
        ("a: |+\n  x\n\n  ", r#"{"a": "x\n\n"}"#),
        ("a: |+\n  x\n\n    ", r#"{"a": "x\n\n  "}"#),
        ("a: |+\n\n", r#"{"a": "\n"}"#),
        ("a: |+\n\n  ", r#"{"a": "\n"}"#),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
    }
}

#[test]
fn a_quoted_scalar_with_a_colon_is_not_a_key() {
    let cases = [
        (r#"- "Status: ok""#, r#"["Status: ok"]"#),
        ("- 'a: b'\n- c", r#"["a: b", "c"]"#),
        (r#""a: b""#, r#""a: b""#),
        (r#"- "a: b": 1"#, r#"[{"a: b": 1}]"#),
        ("- a: 1", r#"[{"a": 1}]"#),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
        assert_round_trips(source);
    }
}

// -- Devin review on #733, round 8 --

#[test]
fn a_list_items_map_is_written_with_its_keys_in_one_column_at_any_indent() {
    let source = "a:\n  - k: 1\n    m:\n      - n: 2\n        o: [3]\n    p: x\n  - q\n";
    let value = as_json(source).unwrap();
    for indent in [2, 3, 4, 8] {
        let output = format_yaml_inner(source, indent, false).unwrap();
        assert_eq!(as_json(&output).unwrap(), value, "indent {indent}:\n{output}");
    }
    assert_eq!(
        format_yaml_inner("- a: 1\n  b: 2", 4, false).unwrap(),
        "-   a: 1\n    b: 2\n"
    );
}

// -- #761: escapes, trailing comments, `a : 1`, and strings a reader would retype --

/// `source` read as JSON, for a cut-short map to fail on: each case is read
/// with an entry after it.
fn assert_reads(source: &str, expected: serde_json::Value) {
    assert_eq!(as_json(source).unwrap_or_else(|e| panic!("{source:?}: {e}")), expected, "{source:?}");
}

#[test]
fn a_double_quoted_scalar_decodes_the_whole_escape_set() {
    let cases = [
        (r#""\0\a\b\t\n\v\f\r\e""#, "\0\u{7}\u{8}\t\n\u{b}\u{c}\r\u{1b}"),
        (r#""\"\/\\\ ""#, "\"/\\ "),
        (r#""\N\_\L\P""#, "\u{85}\u{a0}\u{2028}\u{2029}"),
        (r#""\x41\u00e9\u00E9\U0001F600""#, "Aéé😀"),
        (r#""\ud83d\ude00 \uD83D\uDE00""#, "😀 😀"),
        (r#""C:\\new\\table""#, "C:\\new\\table"),
        ("\"\\\t\"", "\t"),
        (r#""é😀 \x41 日本""#, "é😀 A 日本"),
    ];
    for (quoted, text) in cases {
        let text = serde_json::Value::String(text.to_string());
        // A value, a block key, a flow value, a flow key and a list item; each
        // with an entry after it, so a map cut short fails.
        assert_reads(&format!("a: {quoted}\nz: 1"), serde_json::json!({"a": text, "z": 1}));
        assert_reads(&format!("{quoted}: 1\nz: 2"), serde_json::json!({text.as_str().unwrap(): 1, "z": 2}));
        assert_reads(&format!("a: [{quoted}, 2]\nz: 1"), serde_json::json!({"a": [text, 2], "z": 1}));
        assert_reads(&format!("a: {{{quoted}: 1, y: 2}}\nz: 1"), serde_json::json!({"a": {text.as_str().unwrap(): 1, "y": 2}, "z": 1}));
        assert_reads(&format!("- {quoted}\n- z"), serde_json::json!([text, "z"]));
        assert_reads(&format!("- {quoted}: 1\n  y: 2\n- z"), serde_json::json!([{text.as_str().unwrap(): 1, "y": 2}, "z"]));
    }
}

#[test]
fn single_quotes_and_plain_text_keep_their_backslashes() {
    assert_reads(r#"a: 'C:\new \x41 \u00e9'"#, serde_json::json!({"a": "C:\\new \\x41 \\u00e9"}));
    assert_reads(r#"a: C:\new \x41"#, serde_json::json!({"a": "C:\\new \\x41"}));
}

#[test]
fn a_bad_escape_is_an_error_not_text_passed_through() {
    let bad = [
        (r#""\q""#, "unknown escape"),
        (r#""\d+""#, "unknown escape"),
        (r#""\ud83d""#, "surrogate"),
        (r#""\ude00""#, "surrogate"),
        (r#""\ud83dx""#, "surrogate"),
        (r#""\ud83d\u0041""#, "surrogate"),
        (r#""\ud83d\ud83d""#, "surrogate"),
        (r#""\u12""#, "4 hex digits"),
        (r#""\u12G4""#, "4 hex digits"),
        (r#""\u12é4""#, "4 hex digits"),
        (r#""\x4""#, "2 hex digits"),
        (r#""\xZZ""#, "2 hex digits"),
        (r#""\U0001F60""#, "8 hex digits"),
        (r#""\U00110000""#, "not a character"),
        (r#""\U0000D800""#, "not a character"),
        (r#""\x""#, "2 hex digits"),
    ];
    for (quoted, mentions) in bad {
        assert_refused(&format!("a: {quoted}"), mentions);
        assert_refused(&format!("{quoted}: 1"), mentions);
        assert_refused(&format!("a: [{quoted}]"), mentions);
        assert_refused(&format!("a: {{{quoted}: 1}}"), mentions);
        assert_refused(&format!("- {quoted}"), mentions);
        assert_refused(&format!("[{quoted}]"), mentions);
    }
    assert_refused("a: 1\nb: \"x\\q\"\nc: 3", "unknown escape");
}

#[test]
fn a_trailing_comment_after_a_value_is_a_comment() {
    let cases = [
        ("a: 1 # note\nz: 2", r#"{"a": 1, "z": 2}"#),
        ("a: x y # note\nz: 2", r#"{"a": "x y", "z": 2}"#),
        ("a: x\t# note\nz: 2", r#"{"a": "x", "z": 2}"#),
        ("a: \"x # y\" # note\nz: 2", r#"{"a": "x # y", "z": 2}"#),
        ("a: 'it''s # y' # note\nz: 2", r#"{"a": "it's # y", "z": 2}"#),
        ("a: \"x\"   # note\nz: 2", r#"{"a": "x", "z": 2}"#),
        ("a: [1, \"b # c\"] # note\nz: 2", r#"{"a": [1, "b # c"], "z": 2}"#),
        ("a: {b: 1} # note\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
        ("a: # note\nz: 2", r#"{"a": null, "z": 2}"#),
        ("a:   # note\n  b: 1\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
        ("\"k\": # note\n  b: 1\nz: 2", r#"{"k": {"b": 1}, "z": 2}"#),
        ("- x # note\n- y", r#"["x", "y"]"#),
        ("- \"x # y\" # note\n- 'z' # n", r#"["x # y", "z"]"#),
        ("- # note\n- 1", r#"[null, 1]"#),
        ("- a: 1 # n\n  b: 2 # m\n- c", r#"[{"a": 1, "b": 2}, "c"]"#),
        ("-\n  - x # n\n  - y # m", r#"[["x", "y"]]"#),
        ("a: | # note\n  t # kept\n  # also kept\nz: 2", r#"{"a": "t # kept\n# also kept\n", "z": 2}"#),
        ("a: >- # note\n  t\nz: 2", r#"{"a": "t", "z": 2}"#),
        ("a: x | # y", r#"{"a": "x |"}"#),
        ("x y # note", r#""x y""#),
        ("\"x\" # note", r#""x""#),
        ("a #b: 1", r#""a""#),
        // Not comments: no space before the hash, or inside quotes.
        ("a#b: c#d\nz: 1", r##"{"a#b": "c#d", "z": 1}"##),
        ("a: \"# not\"", r##"{"a": "# not"}"##),
        ("a: '# not'", r##"{"a": "# not"}"##),
        ("a: \"x\"#y", r##"{"a": "\"x\"#y"}"##),
        ("- 'it''s' # c", r#"["it's"]"#),
        ("a: it's # c", r#"{"a": "it's"}"#),
        ("a: it's here # c", r#"{"a": "it's here"}"#),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_reads(source, expected.clone());
        assert_eq!(get_yaml_parse_error(source), None, "{source:?}");
        assert_eq!(as_json(&formatted(source).unwrap()).unwrap(), expected, "{source:?}");
    }
    assert_eq!(formatted("a: 1 # note").unwrap(), "a: 1\n");
}

#[test]
fn a_comment_inside_a_block_scalar_stays() {
    assert_reads(
        "- run: |\n    echo a # b\n    # c\n  name: x # n\n",
        serde_json::json!([{"run": "echo a # b\n# c\n", "name": "x"}]),
    );
}

#[test]
fn whitespace_before_the_colon_is_not_part_of_the_key() {
    let cases = [
        ("a : 1\nz : 2", r#"{"a": 1, "z": 2}"#),
        ("a  : 1", r#"{"a": 1}"#),
        ("a\t: 1", r#"{"a": 1}"#),
        ("a :\n  b : 1\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
        ("a : # note\nz: 2", r#"{"a": null, "z": 2}"#),
        ("\"a\" : 1\nz: 2", r#"{"a": 1, "z": 2}"#),
        ("'a' : 1\nz: 2", r#"{"a": 1, "z": 2}"#),
        ("\"a\"  :\n  b: 1", r#"{"a": {"b": 1}}"#),
        ("- a : 1\n  b : 2\n- c", r#"[{"a": 1, "b": 2}, "c"]"#),
        ("x: {a : 1, \"b\" : 2}\nz: 3", r#"{"x": {"a": 1, "b": 2}, "z": 3}"#),
        ("{a : 1, 'b' : [2]}", r#"{"a": 1, "b": [2]}"#),
        ("a : |\n  t\nz: 1", r#"{"a": "t\n", "z": 1}"#),
        // Not entries: no space after the colon.
        ("a :b", r#""a :b""#),
        ("a :b: 1", r#"{"a :b": 1}"#),
    ];
    for (source, expected) in cases {
        let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_reads(source, expected.clone());
        assert_eq!(as_json(&formatted(source).unwrap()).unwrap(), expected, "{source:?}");
    }
}

#[test]
fn comments_and_escapes_stay_linear_and_never_split_a_character() {
    let started = std::time::Instant::now();
    let big = "x".repeat(1_000_000);
    assert_reads(&format!("a: {big} # note\nz: 1"), serde_json::json!({"a": big, "z": 1}));
    assert_reads(&format!("a: \"{big}\" # note\nz: 1"), serde_json::json!({"a": big, "z": 1}));
    assert_reads(&format!("a: \"{}\"\nz: 1", "\\x41".repeat(200_000)), serde_json::json!({"a": "A".repeat(200_000), "z": 1}));
    assert_reads(&format!("a: [\"{big}\"] # note\nz: 1"), serde_json::json!({"a": [big], "z": 1}));
    let comments = "# one\n".repeat(100_000);
    assert_reads(&format!("{comments}a: 1 # n\n{comments}b: 2 # n"), serde_json::json!({"a": 1, "b": 2}));
    let items = "- x # n\n".repeat(100_000);
    assert_eq!(as_json(&items).unwrap().as_array().unwrap().len(), 100_000);
    let hashes = " #".repeat(200_000);
    assert_reads(&format!("a: x{hashes}"), serde_json::json!({"a": "x"}));
    assert_reads(&format!("a: \"x\"{hashes}"), serde_json::json!({"a": "x"}));
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());

    // Multibyte text next to every delimiter: no panic, same text back.
    assert_reads("é: \"日本\\x41😀\" # ¢ 😀\n😀 : 'ü' # ö", serde_json::json!({"é": "日本A😀", "😀": "ü"}));
    assert_refused("a: \"\\é\"", "unknown escape");
    assert_refused("é: \"\\xé1\"", "2 hex digits");
}

/// Strings that a YAML 1.1 reader (PyYAML) or a 1.2 reader reads as something
/// other than a string, or that start with an alias, anchor or tag.
const RETYPED: &[&str] = &[
    "yes", "Yes", "YES", "no", "No", "NO", "on", "On", "ON", "off", "Off", "OFF", "y", "Y", "n", "N",
    "true", "True", "TRUE", "false", "False", "FALSE", "null", "Null", "NULL", "~",
    "0x1F", "0xff", "0o17", "0b1", "0b1010", "017", "1_000", "1_000.5", "-1_0", "12:30:45", "190:20:30",
    "1", "-1", "+1", "1.5", ".5", "-.5", "1.", "1e3", "1E-3", "1.5e+3", ".inf", "-.inf", "+.inf", ".Inf", ".INF",
    ".nan", ".NaN", ".NAN", "inf", "nan",
    "2024-01-15", "2001-12-14", "2024-1-5", "2001-12-14t21:59:43.10-05:00", "2001-12-14 21:59:43.10 -5",
    "<<", "=",
    "*alias", "*", "!tag", "!!str", "!", "&anchor", "&", "&a b", "*a b", "!t v",
    "@x", "`x", "%x", "? x", "?x", "|", ">", "| x", "> x", "- x", "-", "[x]", "{x}", ",x", "#x", "x #y", "a: b",
    "", " ", " lead", "trail ", "- ", "'q", "\"q",
];

#[test]
fn a_string_a_yaml_reader_would_retype_is_quoted() {
    for text in RETYPED {
        let out = emitted(serde_json::json!(text));
        assert!(out.starts_with('"'), "{text:?} -> {out:?}");
        assert_eq!(as_json(&out).unwrap(), serde_json::json!(text), "{text:?} -> {out:?}");
        let out = emitted(serde_json::json!({ *text: [text, {"k": text}] }));
        assert_eq!(as_json(&out).unwrap(), serde_json::json!({ *text: [text, {"k": text}] }), "{text:?} -> {out:?}");
        assert!(out.starts_with('"'), "key {text:?} -> {out:?}");
        assert!(out.contains(&format!("- {}\n", double_quoted_for_test(text))), "{text:?} -> {out:?}");
    }
}

/// `text` as a JSON string, which is a valid YAML double-quoted scalar when it
/// has no character that needs a YAML-only escape.
fn double_quoted_for_test(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

#[test]
fn a_number_a_bool_and_plain_words_stay_bare() {
    assert_eq!(
        emitted(serde_json::json!({"a": 1, "b": true, "c": 1.5, "d": null, "e": -2, "f": 2.5, "g": false})),
        "a: 1\nb: true\nc: 1.5\nd: null\ne: -2\nf: 2.5\ng: false\n"
    );
    assert_eq!(
        emitted(serde_json::json!({"name": "web", "image": "nginx:1.25"})),
        "name: web\nimage: \"nginx:1.25\"\n"
    );
    for text in ["web", "ok", "yesterday", "online", "offline", "none", "nope", "0xyz", "1_a", "a_1", "2024-01-15x", "x*y", "a!b", "a&b", "v1.2.3", "1.2.3", "a=b", "<<<", "=="] {
        assert_eq!(emitted(serde_json::json!(text)), format!("{text}\n"), "{text:?}");
    }
}

#[test]
fn the_formatter_writes_a_source_plain_scalar_back_plain() {
    // The reader cannot tell `yes` from `"yes"`, and a plain `on:` of a
    // workflow must not change type for a YAML 1.1 reader, so the formatter
    // quotes none of these.
    let source = "name: CI\non:\n  push:\n    branches:\n      - main\nyes: yes\nno: off\nwhen: 2024-01-15\nhex: 0x1F\nref: *alias\nstamp: !!str 5\nanchor: &a x\nmerge: <<\n";
    assert_eq!(formatted(source).unwrap(), source);
    assert_eq!(formatted("on: [a]").unwrap(), "on:\n  - a\n");
}

#[test]
fn json_to_yaml_round_trips_the_tricky_strings() {
    for text in RETYPED {
        let json = serde_json::json!({ "k": text, *text: 1, "list": [text] });
        let yaml = emitted(json.clone());
        assert_eq!(as_json(&yaml).unwrap(), json, "{text:?}:\n{yaml}");
    }
}

#[test]
fn a_control_or_line_separator_character_is_escaped() {
    // A YAML reader refuses raw C0/C1 controls, and reads U+0085, U+2028 and
    // U+2029 as line breaks, so they are written as escapes the reader decodes.
    for text in ["a\u{1}b", "\u{7f}", "x\u{85}y", "\u{2028}", "p\u{2029}q", "\u{8}\u{b}\u{c}\u{1b}", "\u{feff}x"] {
        let out = emitted(serde_json::json!(text));
        assert!(out.starts_with('"') && out.is_ascii(), "{text:?} -> {out:?}");
        assert_eq!(as_json(&out).unwrap(), serde_json::json!(text), "{text:?} -> {out:?}");
        let json = serde_json::json!({ text: [text] });
        assert_eq!(as_json(&emitted(json.clone())).unwrap(), json, "{text:?}");
    }
    assert_eq!(emitted(serde_json::json!("a\u{85}")), "\"a\\N\"\n");
    assert_eq!(emitted(serde_json::json!("é\u{a0}日本😀")), "é\u{a0}日本😀\n");
}

#[test]
fn a_hash_in_a_quoted_value_after_a_tag_or_an_anchor_is_text() {
    // The reader keeps a tag or an anchor as text, and the quotes after it.
    for (source, value) in [
        ("a: !!str \"x # y\"\nz: 1", "!!str \"x # y\""),
        ("a: &b 'x # y'\nz: 1", "&b 'x # y'"),
        ("a: &b !!str \"x # y\" # note\nz: 1", "&b !!str \"x # y\""),
        ("a: !!str x # note\nz: 1", "!!str x"),
        ("a: &b # note\nz: 1", "&b"),
    ] {
        let read = yaml::parser::yaml_to_value(source).unwrap();
        assert_eq!(read, serde_json::json!({"a": value, "z": 1}), "{source}");
    }
    let read = yaml::parser::yaml_to_value("- !!str \"x # y\" # note\n- 2").unwrap();
    assert_eq!(read, serde_json::json!(["!!str \"x # y\"", 2]));
}

#[test]
fn strings_a_reader_would_retype_or_refuse_are_quoted_at_the_edges_too() {
    for (text, written) in [
        (".1_2", "\".1_2\""),
        ("-.1_2", "\"-.1_2\""),
        ("x\u{fffe}", "\"x\\uFFFE\""),
        ("x\u{ffff}", "\"x\\uFFFF\""),
    ] {
        let value = serde_json::json!({ "a": text });
        let out = yaml::emitter::value_to_yaml(&value, &yaml::emitter::EmitOptions::default());
        assert_eq!(out.trim_end(), format!("a: {written}"));
        assert_eq!(yaml::parser::yaml_to_value(&out).unwrap(), value);
    }
}

#[test]
fn a_comment_after_an_anchored_flow_collection_is_a_comment() {
    // Kept, the hash would have the formatter quote the value, and the anchor
    // with it: `*items` would then name nothing.
    let source = "a: &items [one, two] # note\nb: *items\n";
    assert_eq!(formatted(source).unwrap(), "a: &items [one, two]\nb: *items\n");
    for (source, value) in [
        ("- &x [1, \"b # c\"] # note", "&x [1, \"b # c\"]"),
        ("- &x [a#b]", "&x [a#b]"),
        // A quote inside a plain entry is text, and opens nothing.
        ("- &x [say \", \"a # b\", tail] # note", "&x [say \", \"a # b\", tail]"),
        ("- &x [ !!str 'a # b', &y \"c # d\"] # n", "&x [ !!str 'a # b', &y \"c # d\"]"),
        ("- &x [x:\"a, 'b # c'] # n", "&x [x:\"a, 'b # c']"),
        ("- &x [[a]:\"b # c\", 2] # note", "&x [[a]:\"b # c\", 2]"),
        ("- &x [? \"a # b\"] # note", "&x [? \"a # b\"]"),
        ("- &x [!<tag:yaml.org,2002:str> \"a] # b\"] # note", "&x [!<tag:yaml.org,2002:str> \"a] # b\"]"),
        // A comment with a bracket in it is kept: cutting there could cut text.
        ("- &x [1] # see [2]", "&x [1] # see [2]"),
    ] {
        assert_reads(source, serde_json::json!([value]));
    }
    assert_reads(
        "k: !!map {a: 'it''s # y', b: it's} # note",
        serde_json::json!({"k": "!!map {a: 'it''s # y', b: it's}"}),
    );
    assert_reads(
        "k: &x {\"a\" :\"b # c\", d: 2} # note",
        serde_json::json!({"k": "&x {\"a\" :\"b # c\", d: 2}"}),
    );
    assert_reads(
        "k: &x {\"a # b\":'c # d', e: \"f # g\"} # note",
        serde_json::json!({"k": "&x {\"a # b\":'c # d', e: \"f # g\"}"}),
    );
}

#[test]
fn a_colon_in_a_quoted_scalar_after_a_tag_or_an_anchor_is_text() {
    assert_reads("- !!str \"Issue #123: fix login\"", serde_json::json!(["!!str \"Issue #123: fix login\""]));
    assert_reads("&x 'a: b' # note", serde_json::json!("&x 'a: b'"));
    assert_reads("- &x \"a: b\": 1", serde_json::json!([{"&x \"a: b\"": 1}]));
    assert_reads("!!str a: b", serde_json::json!({"!!str a": "b"}));
}

#[test]
fn a_tab_may_follow_the_colon_of_a_key() {
    for (source, expected) in [
        ("a:\t\"x # y\"", r#"{"a": "x # y"}"#),
        ("a:\t\"x # y\" # note\nz:\t2", r#"{"a": "x # y", "z": 2}"#),
        ("\"a\":\t1 # note", r#"{"a": 1}"#),
        ("- a:\t1\n  b:\t'p # q'", r#"[{"a": 1, "b": "p # q"}]"#),
        ("a:\tb: c", r#"{"a": "b: c"}"#),
    ] {
        assert_reads(source, serde_json::from_str(expected).unwrap());
    }
}

#[test]
fn an_escaped_line_break_joins_the_lines() {
    assert_reads("[\"one \\\n   two\"]", serde_json::json!(["one two"]));
    assert_reads("[\"one\\\r\n\ttwo\"]", serde_json::json!(["onetwo"]));
    assert_reads("{\"k\\\n  ey\": 1}", serde_json::json!({"key": 1}));
    // A blank line after it is a line break of the text.
    assert_reads("[\"one\\\n\n  two\"]", serde_json::json!(["one\ntwo"]));
    assert_reads("[\"one\\\n  \\ two\"]", serde_json::json!(["one two"]));
}

#[test]
fn a_radix_prefix_with_only_underscores_is_quoted() {
    // PyYAML resolves these as integers, then fails on them.
    for text in ["0x_", "0b_", "-0x__"] {
        assert_eq!(emitted(serde_json::json!(text)), format!("\"{text}\"\n"));
    }
    assert_eq!(emitted(serde_json::json!("0x")), "0x\n");
}
