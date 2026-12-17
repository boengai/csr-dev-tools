//! What `main`'s `JsonToYamlConverter.tsx`, `src/utils/yaml.spec.ts` and the
//! codec shell's narration do with the source. Each case is named for the one
//! in `yaml.spec.ts` it holds, with the same input and the same expectation.

use super::*;

pub(super) fn to_yaml(source: &str) -> String {
    json_to_yaml_text(source).unwrap()
}

pub(super) fn to_json(source: &str) -> String {
    yaml_to_json_text(source).unwrap()
}

#[test]
fn the_modes_are_json_to_yaml_then_yaml_to_json() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        modes,
        [
            ("json-to-yaml", "JSON → YAML"),
            ("yaml-to-json", "YAML → JSON")
        ]
    );
}

#[test]
fn each_mode_names_its_panes_and_prompts_as_main_does() {
    let panes: Vec<_> = MODES
        .iter()
        .map(|mode| {
            (
                mode.source_label,
                mode.source_placeholder,
                mode.result_label,
                mode.result_placeholder,
            )
        })
        .collect();
    assert_eq!(
        panes,
        [
            (
                "JSON Input",
                "{\"name\":\"John\",\"age\":30}",
                "YAML Output",
                "Paste JSON to convert it to YAML"
            ),
            (
                "YAML Input",
                "name: John\nage: 30",
                "JSON Output",
                "Paste YAML to convert it to JSON"
            )
        ]
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source`, and the
/// mode under `csr-dev-tools-json-to-yaml-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-json-to-yaml-source"),
            Some("csr-dev-tools-yaml-to-json-source")
        ]
    );
    assert_eq!(
        StorageKey::JSON_TO_YAML_MODE.as_str(),
        "csr-dev-tools-json-to-yaml-mode"
    );
}

#[test]
fn the_modes_convert_with_their_own_function() {
    let (to_yaml_mode, to_json_mode) = (&MODES[0], &MODES[1]);
    assert_eq!((to_yaml_mode.convert)("{\"a\":1}").as_deref(), Ok("a: 1\n"));
    assert_eq!(
        (to_json_mode.convert)("a: 1").as_deref(),
        Ok("{\n  \"a\": 1\n}")
    );
}

#[test]
fn the_placeholders_convert() {
    assert_eq!(
        to_yaml(MODES[0].source_placeholder),
        "name: John\nage: 30\n"
    );
    assert_eq!(
        to_json(MODES[1].source_placeholder),
        "{\n  \"name\": \"John\",\n  \"age\": 30\n}"
    );
}

mod javascript;
mod to_json;
mod to_yaml;

// ---- narration

#[test]
fn only_a_failed_conversion_is_narrated() {
    // `main` asks for the parse error after the conversion fails, so a source
    // that converts is not narrated, and neither is a failure with no parse
    // error behind it.
    assert_eq!(narrate(None, "YAML", "failed".to_owned()), "failed");
    assert_eq!(
        narrate(Some("why".to_owned()), "YAML", "failed".to_owned()),
        "Invalid YAML: why"
    );
    assert_eq!(
        narrate(Some("why".to_owned()), "JSON", "failed".to_owned()),
        "Invalid JSON: why"
    );
}

// ---- the journeys

/// `converts JSON to YAML`, `data-tools-extended.spec.ts`.
#[test]
fn the_journeys_input_is_converted() {
    assert_eq!(
        to_yaml("{\"name\":\"John\",\"age\":30}"),
        "name: John\nage: 30\n"
    );
}

/// The layout contract's bad input (`e2e/parity/layout-fixtures.ts`).
#[test]
fn the_contracts_bad_input_is_narrated() {
    assert_eq!(
        json_to_yaml_text("{bad").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}

// ---- round trip

#[test]
fn json_to_yaml_to_json_keeps_the_data() {
    let original = "{\"name\":\"John\",\"age\":30,\"tags\":[\"dev\",\"tools\"],\"nested\":{\"key\":\"value\"}}";
    let parsed: serde_json::Value = serde_json::from_str(original).unwrap();
    let back: serde_json::Value = serde_json::from_str(&to_json(&to_yaml(original))).unwrap();
    assert_eq!(back, parsed);
}
