//! Two floats `main`'s `parsers` wasm gets wrong, found by Devin on the JSON ↔
//! XML port (#595) and held here as JavaScript has them (#754): `main` reads
//! `1.0000000000000003` one ULP off (`…004`), and refuses `1.7976931348623158e308`,
//! which rounds to `f64::MAX`. The answer must not depend on which crates share
//! the build (`persist` turned `serde_json`'s `float_roundtrip` on for the app),
//! so these run on `logic-parsers` alone, and `declares_the_feature` holds the
//! declaration itself: a workspace test run unifies the features, so the other
//! tests would still pass if `logic-parsers` dropped it.

use logic_parsers::{
    json_to_toml, json_to_xml, json_to_yaml, toml_to_json, xml_to_json, yaml_to_json,
};

/// `JSON.parse` reads this as `1.0000000000000002`, and writes it so.
const ULP: &str = "1.0000000000000003";
const ULP_JS: &str = "1.0000000000000002";
/// It rounds to `f64::MAX`, which JavaScript writes as `1.7976931348623157e+308`.
const MAX: &str = "1.7976931348623158e308";
const MAX_JS: &str = "1.7976931348623157e+308";

fn json(text: &str) -> String {
    format!("{{\"a\":{text}}}")
}

#[test]
fn json_to_xml_reads_and_writes_the_two_floats_as_javascript_does() {
    assert_eq!(json_to_xml(&json(ULP)), Ok(format!("<a>{ULP_JS}</a>\n")));
    assert_eq!(json_to_xml(&json(MAX)), Ok(format!("<a>{MAX_JS}</a>\n")));
    // Inside an array, which is written element by element.
    assert_eq!(
        json_to_xml(&format!("{{\"a\":[{ULP},{MAX}]}}")),
        Ok(format!("<a>{ULP_JS}</a>\n<a>{MAX_JS}</a>\n"))
    );
}

#[test]
fn xml_to_json_writes_the_two_floats_as_javascript_does() {
    for (read, written) in [(ULP, ULP_JS), (MAX, MAX_JS)] {
        assert_eq!(
            xml_to_json(&format!("<a>{read}</a>")),
            Ok(format!("{{\n  \"a\": {written}\n}}"))
        );
    }
}

#[test]
fn json_to_yaml_and_back_keeps_the_two_floats_as_javascript_has_them() {
    for (read, written) in [(ULP, ULP_JS), (MAX, MAX_JS)] {
        let yaml = json_to_yaml(&json(read));
        assert_eq!(yaml, Ok(format!("a: {written}\n")));
        assert_eq!(
            yaml_to_json(&yaml.unwrap(), 2),
            Ok(format!("{{\n  \"a\": {written}\n}}"))
        );
    }
}

#[test]
fn json_to_toml_and_back_keeps_the_two_floats_as_javascript_has_them() {
    for (read, written) in [(ULP, ULP_JS), (MAX, MAX_JS)] {
        let toml = json_to_toml(&json(read));
        assert_eq!(toml, Ok(format!("a = {written}\n")));
        assert_eq!(
            toml_to_json(&toml.unwrap()),
            Ok(format!("{{\n  \"a\": {written}\n}}"))
        );
    }
}

/// What `f64` cannot hold is still refused, as `main` refuses it.
#[test]
fn a_number_past_the_range_of_a_double_is_refused() {
    for big in ["1e999", "1.7976931348623159e308", "-1e309"] {
        let error = json_to_xml(&json(big)).unwrap_err();
        assert!(error.starts_with("number out of range"), "{big}: {error}");
    }
}

#[test]
fn the_neighbours_of_the_two_floats_are_read_as_javascript_reads_them() {
    // The doubles on each side of 1, and the largest and the smallest.
    for (read, written) in [
        ("1.0000000000000002", "1.0000000000000002"),
        ("1.0000000000000004", "1.0000000000000004"),
        ("0.9999999999999999", "0.9999999999999999"),
        ("1.7976931348623157e308", MAX_JS),
        ("5e-324", "5e-324"),
        ("2.2250738585072014e-308", "2.2250738585072014e-308"),
    ] {
        assert_eq!(
            json_to_xml(&json(read)),
            Ok(format!("<a>{written}</a>\n")),
            "{read}"
        );
    }
}

#[test]
fn declares_the_feature() {
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|line| line.starts_with("serde_json"))
        .unwrap();
    assert!(line.contains("\"float_roundtrip\""), "{line}");
}
