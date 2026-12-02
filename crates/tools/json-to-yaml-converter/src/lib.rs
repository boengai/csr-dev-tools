//! JSON ↔ YAML, `main`'s `src/components/feature/data/JsonToYamlConverter.tsx`:
//! JSON written as block YAML, and YAML read back as JSON. It saves its mode,
//! and each mode's source.
//!
//! `main`'s codec shell names a failed conversion by the format of the source:
//! when the source does not parse, the message is `Invalid JSON: <reason>` or
//! `Invalid YAML: <reason>`, and any other message flows through as it is.

use logic_json_tools::get_json_parse_error;
use logic_parsers::{get_yaml_parse_error, json_to_yaml, yaml_to_json};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    JsonToYamlConverter,
    extern "json_to_yaml_converter" fn JsonToYamlConverterEntry() -> ToolView<Codec>
);

const MODES: &[CodecMode] = &[
    CodecMode {
        key: "json-to-yaml",
        label: "JSON → YAML",
        source_label: "JSON Input",
        source_placeholder: "{\"name\":\"John\",\"age\":30}",
        result_label: "YAML Output",
        result_placeholder: "Paste JSON to convert it to YAML",
        source_key: Some(StorageKey::JSON_TO_YAML_SOURCE),
        convert: json_to_yaml_text,
    },
    CodecMode {
        key: "yaml-to-json",
        label: "YAML → JSON",
        source_label: "YAML Input",
        source_placeholder: "name: John\nage: 30",
        result_label: "JSON Output",
        result_placeholder: "Paste YAML to convert it to JSON",
        source_key: Some(StorageKey::YAML_TO_JSON_SOURCE),
        convert: yaml_to_json_text,
    },
];

/// What `main` indents the JSON it writes by: the Tool has no control for it.
const INDENT: u32 = 2;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonToYamlConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::JsonToYamlConverter.tool().description),
        mode_key: StorageKey::JSON_TO_YAML_MODE,
        modes: MODES,
    })
}

/// The JSON as block YAML.
fn json_to_yaml_text(source: &str) -> Result<String, String> {
    json_to_yaml(source).map_err(|error| narrate(get_json_parse_error(source), "JSON", error))
}

/// The YAML as JSON.
fn yaml_to_json_text(source: &str) -> Result<String, String> {
    yaml_to_json(source, INDENT)
        .map_err(|error| narrate(get_yaml_parse_error(source), "YAML", error))
}

/// `Invalid <format>: <reason>` when the source does not parse, else the
/// conversion's own message.
fn narrate(parse_error: Option<String>, format: &str, error: String) -> String {
    parse_error.map_or(error, |reason| format!("Invalid {format}: {reason}"))
}

#[cfg(test)]
mod tests;
