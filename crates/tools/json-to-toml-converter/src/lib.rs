//! JSON ↔ TOML, `main`'s `src/components/feature/data/JsonToTomlConverter.tsx`:
//! a TOML document read as JSON, and a JSON object written as TOML. It saves
//! its mode, and each mode's source.
//!
//! `main`'s codec shell names a failed conversion by the format of the source:
//! when the source does not parse, the message is `Invalid TOML: <reason>` or
//! `Invalid JSON: <reason>`, and any other message (a JSON root that is not an
//! object) flows through as it is.

use logic_json_tools::get_json_parse_error;
use logic_parsers::{get_toml_parse_error, json_to_toml, toml_to_json};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    JsonToTomlConverter,
    extern "json_to_toml_converter" fn JsonToTomlConverterEntry() -> ToolView<Codec>
);

/// TOML → JSON is the first mode, as it is on `main`.
const MODES: &[CodecMode] = &[
    CodecMode {
        key: "toml-to-json",
        label: "TOML → JSON",
        source_label: "TOML Input",
        source_placeholder: "[server]\nhost = \"localhost\"\nport = 8080",
        result_label: "JSON Output",
        result_placeholder: "Paste TOML to convert it to JSON",
        source_key: Some(StorageKey::TOML_TO_JSON_SOURCE),
        convert: toml_to_json_text,
    },
    CodecMode {
        key: "json-to-toml",
        label: "JSON → TOML",
        source_label: "JSON Input",
        source_placeholder: "{\n  \"server\": {\n    \"host\": \"localhost\",\n    \"port\": 8080\n  }\n}",
        result_label: "TOML Output",
        result_placeholder: "Paste JSON to convert it to TOML",
        source_key: Some(StorageKey::JSON_TO_TOML_SOURCE),
        convert: json_to_toml_text,
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonToTomlConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::JsonToTomlConverter.tool().description),
        mode_key: StorageKey::JSON_TO_TOML_MODE,
        modes: MODES,
    })
}

/// The TOML as JSON.
fn toml_to_json_text(source: &str) -> Result<String, String> {
    toml_to_json(source).map_err(|error| narrate(get_toml_parse_error(source), "TOML", error))
}

/// The JSON object as TOML.
fn json_to_toml_text(source: &str) -> Result<String, String> {
    json_to_toml(source).map_err(|error| narrate(get_json_parse_error(source), "JSON", error))
}

/// `Invalid <format>: <reason>` when the source does not parse, else the
/// conversion's own message.
fn narrate(parse_error: Option<String>, format: &str, error: String) -> String {
    parse_error.map_or(error, |reason| format!("Invalid {format}: {reason}"))
}

#[cfg(test)]
mod tests;
