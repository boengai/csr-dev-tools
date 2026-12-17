//! What `main`'s `JsonToTomlConverter.tsx` and the codec shell's narration do
//! with the source. `main` has no unit spec for this Tool: its journey is in
//! `data-tools-extended.spec.ts`, and the conversions are the `parsers` wasm
//! package's, which `javascript.rs` compares with this Tool's, case by case.

use super::*;

fn to_json(source: &str) -> String {
    toml_to_json_text(source).unwrap()
}

fn to_toml(source: &str) -> String {
    json_to_toml_text(source).unwrap()
}

mod javascript;
mod to_json_cases;
mod to_toml_cases;

// ---- the modes

#[test]
fn toml_to_json_is_the_first_mode_as_on_main() {
    let labels: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        labels,
        [
            ("toml-to-json", "TOML → JSON"),
            ("json-to-toml", "JSON → TOML")
        ]
    );
}

#[test]
fn each_mode_names_its_panes_and_prompts_as_main_does() {
    let toml_mode = &MODES[0];
    assert_eq!(toml_mode.source_label, "TOML Input");
    assert_eq!(
        toml_mode.source_placeholder,
        "[server]\nhost = \"localhost\"\nport = 8080"
    );
    assert_eq!(toml_mode.result_label, "JSON Output");
    assert_eq!(
        toml_mode.result_placeholder,
        "Paste TOML to convert it to JSON"
    );
    let json_mode = &MODES[1];
    assert_eq!(json_mode.source_label, "JSON Input");
    assert_eq!(
        json_mode.source_placeholder,
        "{\n  \"server\": {\n    \"host\": \"localhost\",\n    \"port\": 8080\n  }\n}"
    );
    assert_eq!(json_mode.result_label, "TOML Output");
    assert_eq!(
        json_mode.result_placeholder,
        "Paste JSON to convert it to TOML"
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source`, and the
/// mode under `csr-dev-tools-json-to-toml-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-toml-to-json-source"),
            Some("csr-dev-tools-json-to-toml-source")
        ]
    );
    assert_eq!(
        StorageKey::JSON_TO_TOML_MODE.as_str(),
        "csr-dev-tools-json-to-toml-mode"
    );
}

#[test]
fn the_placeholders_convert_into_each_other() {
    let json = to_json(MODES[0].source_placeholder);
    assert_eq!(
        json,
        "{\n  \"server\": {\n    \"host\": \"localhost\",\n    \"port\": 8080\n  }\n}"
    );
    assert_eq!(
        to_toml(MODES[1].source_placeholder),
        "[server]\nhost = \"localhost\"\nport = 8080\n"
    );
}

#[test]
fn each_mode_converts_with_its_own_function() {
    assert_eq!(
        (MODES[0].convert)("a = 1").as_deref(),
        Ok("{\n  \"a\": 1\n}")
    );
    assert_eq!((MODES[1].convert)("{\"a\":1}").as_deref(), Ok("a = 1\n"));
}

// ---- narration

#[test]
fn only_a_failed_conversion_is_narrated() {
    // `main` asks for the parse error after the conversion fails, so a source
    // that converts is not narrated, and neither is a failure with no parse
    // error behind it.
    assert_eq!(narrate(None, "TOML", "failed".to_owned()), "failed");
    assert_eq!(
        narrate(Some("why".to_owned()), "TOML", "failed".to_owned()),
        "Invalid TOML: why"
    );
    assert_eq!(
        narrate(Some("why".to_owned()), "JSON", "failed".to_owned()),
        "Invalid JSON: why"
    );
}

// ---- the journeys

/// `converts TOML to JSON`, `data-tools-extended.spec.ts`: the fixture
/// (`dataConversionData.toml`) is a table with a string and a number.
#[test]
fn the_journeys_input_is_converted() {
    assert_eq!(
        to_json("[database]\nserver = \"192.168.1.1\"\nport = 5432"),
        "{\n  \"database\": {\n    \"server\": \"192.168.1.1\",\n    \"port\": 5432\n  }\n}"
    );
}

/// The layout contract's bad input (`e2e/parity/layout-fixtures.ts`).
#[test]
fn the_contracts_bad_input_is_narrated() {
    assert_eq!(
        toml_to_json_text("a = \"unterminated").unwrap_err(),
        "Invalid TOML: Unterminated string"
    );
}

// ---- round trip

#[test]
fn toml_to_json_to_toml_keeps_the_data() {
    let original = "name = \"John\"\n\n[server]\nhost = \"localhost\"\nports = [8000, 8001]\n";
    let json = to_json(original);
    assert_eq!(to_toml(&json), original);
}
