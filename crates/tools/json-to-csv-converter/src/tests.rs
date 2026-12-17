//! What `main`'s `JsonToCsvConverter.tsx`, `src/utils/csv.spec.ts` and the
//! codec shell's narration do with the source. Each case is named for the one
//! in `csv.spec.ts` it holds, with the same input and the same expectation.

use super::*;

pub(super) const SHAPE: &str = "(e.g., [{\"name\": \"Alice\"}])";

pub(super) fn to_csv(source: &str) -> String {
    json_to_csv_text(source).unwrap()
}

pub(super) fn to_json(source: &str) -> String {
    csv_to_json_text(source).unwrap()
}

/// The CSV as `main`'s `JSON.parse(csvToJson(…))` reads it.
pub(super) fn rows(source: &str) -> Vec<serde_json::Value> {
    serde_json::from_str(&to_json(source)).unwrap()
}

#[test]
fn the_modes_are_json_to_csv_then_csv_to_json() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        modes,
        [("json-to-csv", "JSON → CSV"), ("csv-to-json", "CSV → JSON")]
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
                "[{\"name\":\"Alice\",\"age\":30}]",
                "CSV Output",
                "Paste a JSON array to convert it to CSV"
            ),
            (
                "CSV Input",
                "name,age\nAlice,30\nBob,25",
                "JSON Output",
                "Paste CSV to convert it to JSON"
            )
        ]
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source` (the
/// `csv-to-json` one is not under `json-to-csv`), and the mode under
/// `csr-dev-tools-json-to-csv-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-json-to-csv-source"),
            Some("csr-dev-tools-csv-to-json-source")
        ]
    );
    assert_eq!(
        StorageKey::JSON_TO_CSV_MODE.as_str(),
        "csr-dev-tools-json-to-csv-mode"
    );
}

#[test]
fn the_modes_convert_with_their_own_function() {
    let (to_csv_mode, to_json_mode) = (&MODES[0], &MODES[1]);
    assert_eq!((to_csv_mode.convert)("[{\"a\":1}]").as_deref(), Ok("a\n1"));
    assert_eq!(
        (to_json_mode.convert)("a\n1").as_deref(),
        Ok("[\n  {\n    \"a\": \"1\"\n  }\n]")
    );
}

#[test]
fn the_placeholders_convert() {
    assert_eq!(to_csv(MODES[0].source_placeholder), "age,name\n30,Alice");
    assert_eq!(
        rows(MODES[1].source_placeholder),
        [
            serde_json::json!({"name": "Alice", "age": "30"}),
            serde_json::json!({"name": "Bob", "age": "25"})
        ]
    );
}

mod javascript;
mod to_csv;
mod to_json;

// ---- getCsvParseError

#[test]
fn only_a_failed_conversion_is_narrated() {
    // `main` asks for the parse error after the conversion fails, so a CSV
    // that converts is not narrated, and neither is a failure with no parse
    // error behind it.
    assert_eq!(narrate(None, "CSV", "failed".to_owned()), "failed");
    assert_eq!(
        narrate(Some("why".to_owned()), "CSV", "failed".to_owned()),
        "Invalid CSV: why"
    );
    assert_eq!(
        narrate(Some("why".to_owned()), "JSON", "failed".to_owned()),
        "Invalid JSON: why"
    );
}

// ---- round trips

#[test]
fn json_to_csv_to_json_keeps_the_data() {
    let original = "[{\"name\":\"Alice\",\"age\":\"30\"},{\"name\":\"Bob\",\"age\":\"25\"}]";
    let parsed: serde_json::Value = serde_json::from_str(original).unwrap();
    let back: serde_json::Value = serde_json::from_str(&to_json(&to_csv(original))).unwrap();
    assert_eq!(back, parsed);
}

#[test]
fn csv_to_json_to_csv_keeps_the_data() {
    let original = "age,name\n30,Alice\n25,Bob";
    assert_eq!(to_csv(&to_json(original)), original);
}

// ---- the journey

/// `converts JSON array to CSV`, `data-tools-extended.spec.ts`.
#[test]
fn the_journeys_input_is_converted() {
    assert_eq!(
        to_csv("[{\"name\":\"Alice\",\"age\":30}]"),
        "age,name\n30,Alice"
    );
}

/// The layout contract's bad input (`e2e/parity/layout-fixtures.ts`).
#[test]
fn the_contracts_bad_input_is_narrated() {
    assert_eq!(
        json_to_csv_text("{bad").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}
