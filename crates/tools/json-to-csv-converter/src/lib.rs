//! JSON ↔ CSV, `main`'s `src/components/feature/data/JsonToCsvConverter.tsx`:
//! a JSON array of objects written as CSV, and a CSV read back as a JSON array
//! of objects. It saves its mode, and each mode's source.
//!
//! `main`'s codec shell names a failed conversion by the format of the source:
//! when the source does not parse, the message is `Invalid JSON: <reason>` or
//! `Invalid CSV: <reason>`, and any other message (the shape of the JSON, a
//! repeated CSV header) flows through as it is.

use logic_csv::{csv_to_json, json_to_csv, validate_csv};
use logic_json_tools::get_json_parse_error;
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    JsonToCsvConverter,
    extern "json_to_csv_converter" fn JsonToCsvConverterEntry() -> ToolView<Codec>
);

const MODES: &[CodecMode] = &[
    CodecMode {
        key: "json-to-csv",
        label: "JSON → CSV",
        source_label: "JSON Input",
        source_placeholder: "[{\"name\":\"Alice\",\"age\":30}]",
        result_label: "CSV Output",
        result_placeholder: "Paste a JSON array to convert it to CSV",
        source_key: Some(StorageKey::JSON_TO_CSV_SOURCE),
        convert: json_to_csv_text,
    },
    CodecMode {
        key: "csv-to-json",
        label: "CSV → JSON",
        source_label: "CSV Input",
        source_placeholder: "name,age\nAlice,30\nBob,25",
        result_label: "JSON Output",
        result_placeholder: "Paste CSV to convert it to JSON",
        source_key: Some(StorageKey::CSV_TO_JSON_SOURCE),
        convert: csv_to_json_text,
    },
];

/// What `main` indents the JSON it writes by: the Tool has no control for it.
const INDENT: u32 = 2;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonToCsvConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::JsonToCsvConverter.tool().description),
        mode_key: StorageKey::JSON_TO_CSV_MODE,
        modes: MODES,
    })
}

/// The JSON array of objects as CSV.
fn json_to_csv_text(source: &str) -> Result<String, String> {
    json_to_csv(source).map_err(|error| narrate(get_json_parse_error(source), "JSON", error))
}

/// The CSV as a JSON array of objects.
fn csv_to_json_text(source: &str) -> Result<String, String> {
    csv_to_json(source, INDENT).map_err(|error| narrate(validate_csv(source), "CSV", error))
}

/// `Invalid <format>: <reason>` when the source does not parse, else the
/// conversion's own message.
fn narrate(parse_error: Option<String>, format: &str, error: String) -> String {
    parse_error.map_or(error, |reason| format!("Invalid {format}: {reason}"))
}

#[cfg(test)]
mod tests;
