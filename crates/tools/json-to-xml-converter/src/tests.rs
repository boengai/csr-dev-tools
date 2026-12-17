//! What `main`'s `JsonToXmlConverter.tsx` and the codec shell's narration do
//! with the source. `main` has no unit spec for this Tool: its journey is in
//! `data-tools-extended.spec.ts`, and the conversions are the `parsers` wasm
//! package's, which `javascript.rs` compares with this Tool's, case by case.

use super::*;

fn to_json(source: &str) -> String {
    xml_to_json_text(source).unwrap()
}

fn to_xml(source: &str) -> String {
    json_to_xml_text(source).unwrap()
}

mod bounds;
mod differences;
mod javascript;
mod to_json_cases;
mod to_xml_cases;

// ---- the modes

#[test]
fn xml_to_json_is_the_first_mode_as_on_main() {
    let labels: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        labels,
        [("xml-to-json", "XML → JSON"), ("json-to-xml", "JSON → XML")]
    );
}

#[test]
fn each_mode_names_its_panes_and_prompts_as_main_does() {
    let xml_mode = &MODES[0];
    assert_eq!(xml_mode.source_label, "XML Input");
    assert_eq!(
        xml_mode.source_placeholder,
        "<root>\n  <name>John</name>\n  <age>30</age>\n</root>"
    );
    assert_eq!(xml_mode.result_label, "JSON Output");
    assert_eq!(
        xml_mode.result_placeholder,
        "Paste XML to convert it to JSON"
    );
    let json_mode = &MODES[1];
    assert_eq!(json_mode.source_label, "JSON Input");
    assert_eq!(
        json_mode.source_placeholder,
        "{\n  \"root\": {\n    \"name\": \"John\",\n    \"age\": 30\n  }\n}"
    );
    assert_eq!(json_mode.result_label, "XML Output");
    assert_eq!(
        json_mode.result_placeholder,
        "Paste JSON to convert it to XML"
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source`, and the
/// mode under `csr-dev-tools-json-to-xml-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-xml-to-json-source"),
            Some("csr-dev-tools-json-to-xml-source")
        ]
    );
    assert_eq!(
        StorageKey::JSON_TO_XML_MODE.as_str(),
        "csr-dev-tools-json-to-xml-mode"
    );
}

#[test]
fn the_placeholders_convert_into_each_other() {
    let json = to_json(MODES[0].source_placeholder);
    assert_eq!(json, MODES[1].source_placeholder);
    assert_eq!(
        to_xml(MODES[1].source_placeholder),
        format!("{}\n", MODES[0].source_placeholder)
    );
}

#[test]
fn each_mode_converts_with_its_own_function() {
    assert_eq!(
        (MODES[0].convert)("<a>1</a>").as_deref(),
        Ok("{\n  \"a\": 1\n}")
    );
    assert_eq!((MODES[1].convert)("{\"a\":1}").as_deref(), Ok("<a>1</a>\n"));
}

// ---- narration

#[test]
fn only_a_failed_conversion_is_narrated() {
    // `main` asks for the parse error after the conversion fails, so a source
    // that converts is not narrated, and neither is a failure with no parse
    // error behind it.
    assert_eq!(narrate("XML", None, "failed".to_owned()), "failed");
    assert_eq!(
        narrate("XML", Some("why".to_owned()), "failed".to_owned()),
        "Invalid XML: why"
    );
    assert_eq!(
        narrate("JSON", Some("why".to_owned()), "failed".to_owned()),
        "Invalid JSON: why"
    );
}

// ---- the journeys

/// `converts XML to JSON`, `data-tools-extended.spec.ts`: the fixture
/// (`dataConversionData.xml`) is `<root><name>test</name><value>123</value></root>`.
#[test]
fn the_journeys_input_is_converted() {
    assert_eq!(
        to_json("<root><name>test</name><value>123</value></root>"),
        "{\n  \"root\": {\n    \"name\": \"test\",\n    \"value\": 123\n  }\n}"
    );
}

/// The layout contract's bad input (`e2e/parity/layout-fixtures.ts`).
#[test]
fn the_contracts_bad_input_is_narrated() {
    assert_eq!(
        xml_to_json_text("<a><b></a>").unwrap_err(),
        "Invalid XML: Mismatched closing tag: expected </b>, found </a>"
    );
}

#[test]
fn invalid_json_is_narrated() {
    assert_eq!(
        json_to_xml_text("{invalid}").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}

// ---- round trip

#[test]
fn xml_to_json_to_xml_keeps_the_data() {
    let original = "<root>\n  <name>John</name>\n  <tags>a</tags>\n  <tags>b</tags>\n</root>\n";
    let json = to_json(original);
    assert_eq!(to_xml(&json), original);
}
