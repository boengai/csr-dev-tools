//! The YAML this crate writes, read back by `logic-parsers`, which the Tool
//! reads YAML with: each value comes back as the text it was (#1074).

use super::*;

/// `source` as YAML, read back as a JSON object.
fn read_back(source: &str) -> Value {
    let written = env_to_yaml(source).unwrap().text;
    let json = logic_parsers::yaml_to_json(&written, 2)
        .unwrap_or_else(|error| panic!("{written:?} does not read back: {error}"));
    serde_json::from_str(&json).unwrap()
}

fn as_written(source: &str) -> Value {
    serde_json::from_str(&env_to_compact_json(source).unwrap().text).unwrap()
}

#[test]
fn a_byte_order_mark_or_noncharacter_in_a_value_reads_back() {
    for value in [
        "a\u{feff}b",
        "\u{feff}b",
        "a\u{feff}",
        "a\u{fffe}b",
        "a\u{ffff}b",
        "\u{fffe}",
        "\u{ffff}",
        "\u{feff}\u{fffe}\u{ffff}",
    ] {
        let source = format!("A=\"{value}\"\nB=x{value}");
        assert_eq!(read_back(&source), as_written(&source), "{value:?}");
    }
}

#[test]
fn a_byte_order_mark_or_noncharacter_in_a_key_reads_back() {
    for key in ["k\u{feff}", "\u{feff}k", "k\u{ffff}k", "\u{fffe}"] {
        let source = format!("\"{key}\"=1");
        assert_eq!(read_back(&source), as_written(&source), "{key:?}");
    }
}

/// A key or a value that holds a tab or a quote, the characters `main` quotes
/// and the shared reader reads back (#1074).
#[test]
fn a_tab_or_a_quote_in_a_key_or_a_value_reads_back() {
    for source in [
        "A=a\tb",
        "\"A\tB\"=1",
        "\"a\\\"b\"=one",
        "\"it's\"=1",
        "\"a:\\\"\\n\"=1",
        "A=say \"hi\"",
    ] {
        assert_eq!(read_back(source), as_written(source), "{source:?}");
    }
}
