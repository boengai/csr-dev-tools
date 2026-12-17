//! A version-1 slot position becomes JavaScript's `String(Number(key))`.
//! Every expected text is what Node 24 prints.

use persist::{Layout, LayoutTools, MemoryStore};
use serde_json::{Value, json};

/// No default slot, so the migrated one is the only one.
const TOOLS: LayoutTools<'static> = LayoutTools {
    known: &["a"],
    renamed: &[],
    defaults: &[],
};

/// The position a version-1 slot under `key` is written back at.
fn position(key: &str) -> String {
    let raw = json!({ "state": { "value": { key: "a" } }, "version": 1 }).to_string();
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    Layout::load(&store, "k", &TOOLS);
    let written = store.snapshot().remove("k").unwrap_or_default();
    let written: Value = serde_json::from_str(&written).unwrap_or_default();
    let slots = written["state"]["value"].as_object();
    slots
        .into_iter()
        .flat_map(|slots| slots.keys().cloned())
        .collect()
}

fn check(cases: &[(&str, &str)]) {
    for (key, node) in cases {
        assert_eq!(position(key), *node, "{key:?}");
    }
}

#[test]
fn a_hex_octal_or_binary_key_is_read_as_javascript_reads_it() {
    check(&[
        ("0x1", "1"),
        ("0X1f", "31"),
        ("0xAbC", "2748"),
        ("0x1e5", "485"),
        ("0o17", "15"),
        ("0O7", "7"),
        ("0b101", "5"),
        ("0B1", "1"),
        ("0x0", "0"),
        (" 0x10\n", "16"),
    ]);
}

#[test]
fn a_prefix_takes_no_sign_no_point_and_only_its_own_digits() {
    for key in [
        "0x",
        "0b",
        "0o",
        "0b2",
        "0o8",
        "0xg",
        "-0x1",
        "+0x1",
        "-0x0",
        "0x1.8",
        "00x1",
        "0x_1",
        "0x+1",
        "1_000",
        "0x\u{ff11}",
    ] {
        assert_eq!(position(key), "NaN", "{key:?}");
    }
}

#[test]
fn a_long_one_is_rounded_once_to_the_nearest_double_ties_to_even() {
    check(&[
        ("0x1fffffffffffff", "9007199254740991"),
        ("0x20000000000001", "9007199254740992"),
        ("0x20000000000003", "9007199254740996"),
        ("0x1fffffffffffff8", "144115188075855870"),
        ("0xfffffffffffffbff", "18446744073709550000"),
        ("0xfffffffffffffc00", "18446744073709552000"),
        ("0xffffffffffffffff", "18446744073709552000"),
        // A 1 past the first 64 bits breaks the tie upwards.
        ("0x20000000000001000000000", "6.189700196426902e+26"),
        ("0x20000000000001000000001", "6.189700196426903e+26"),
        ("0o400000000000000001", "9007199254740992"),
        ("0o777777777777777777777777777777", "1.2379400392853803e+27"),
        (
            "0b100000000000000000000000000000000000000000000000000001",
            "9007199254740992",
        ),
        (
            "0b100000000000000000000000000000000000000000000000000011",
            "9007199254740996",
        ),
    ]);
    // The 54th bit ties; a 1 as the 64th bit and another past it break the tie.
    let key = format!("0b1{}1{}11", "0".repeat(52), "0".repeat(9));
    assert_eq!(position(&key), "18446744073709556000");
}

#[test]
fn a_prefixed_number_too_large_for_a_double_is_infinity() {
    let zeros = |count| "0".repeat(count);
    assert_eq!(position(&format!("0x{}1", zeros(300))), "1");
    assert_eq!(position(&format!("0x{}", "f".repeat(256))), "Infinity");
    assert_eq!(position(&format!("0x1{}", zeros(256))), "Infinity");
    let largest = format!("0x{}8{}", "f".repeat(13), zeros(242));
    assert_eq!(position(&largest), "1.7976931348623157e+308");
}

#[test]
fn a_decimal_key_takes_what_javascript_takes() {
    check(&[
        ("1.", "1"),
        ("+.5", "0.5"),
        ("-.5e1", "-5"),
        ("010", "10"),
        ("-0", "0"),
        ("5e-400", "0"),
        ("1e400", "Infinity"),
        ("-1e400", "-Infinity"),
        (".", "NaN"),
        (".e1", "NaN"),
        ("1e", "NaN"),
        ("e1", "NaN"),
        ("1e+", "NaN"),
        ("++1", "NaN"),
        ("1 2", "NaN"),
        ("\u{ff11}", "NaN"),
        ("", "0"),
        ("  \t", "0"),
        ("\u{feff}", "0"),
        ("\u{feff}1", "1"),
        ("\u{85}1", "NaN"),
        ("1\u{180e}", "NaN"),
        ("\u{200b}1", "NaN"),
    ]);
}

/// Every `c` for which Node's `Number(c + "1" + c)` is 1, `0` aside.
const NODE_SPACES: &str = "\t\n\u{b}\u{c}\r \u{a0}\u{1680}\
    \u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200a}\
    \u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

#[test]
fn the_space_around_a_key_is_javascripts_not_rusts() {
    // None of them is past U+FFFF.
    let trimmed: String = ('\0'..='\u{ffff}')
        .filter(|&c| c != '0' && position(&format!("{c}1{c}")) == "1")
        .collect();
    assert_eq!(trimmed, NODE_SPACES);
}
