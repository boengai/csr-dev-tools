//! Escaped JSON Stringifier, `main`'s
//! `src/components/feature/data/EscapedJsonStringifier.tsx`: JSON escaped as
//! the inside of a string, with an option to escape it twice, and an escaped
//! string parsed back to the JSON it holds. It saves its mode, and each mode's
//! source; the option, a checkbox in the controls row that shows only while
//! stringifying, is not saved, as on `main`.

use logic_escaped_json::{parse_stringified_json, stringify_json};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CHECKED, ChosenMode, CodecCheckbox, CodecCheckboxProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    EscapedJsonStringifier,
    extern "escaped_json_stringifier" fn EscapedJsonStringifierEntry() -> ToolView<Codec>
);

const MODES: &[ChosenMode] = &[
    ChosenMode {
        key: "stringify",
        label: "Stringify JSON",
        source_label: "JSON Input",
        source_placeholder: "{\"name\":\"John\",\"age\":30}",
        result_label: "Escaped Output",
        result_placeholder: "Paste JSON to escape it as a string",
        source_key: Some(StorageKey::ESCAPED_JSON_STRINGIFY_SOURCE),
        convert: stringify,
    },
    ChosenMode {
        key: "parse",
        label: "Parse Escaped JSON",
        source_label: "Escaped String Input",
        source_placeholder: "{\\\"name\\\":\\\"John\\\",\\\"age\\\":30}",
        result_label: "Parsed JSON",
        result_placeholder: "Paste an escaped JSON string to parse it",
        source_key: Some(StorageKey::ESCAPED_JSON_PARSE_SOURCE),
        convert: parse,
    },
];

static DOUBLE_ESCAPE: CodecCheckbox = CodecCheckbox {
    label: "Double Escape",
    id: "double-escape",
    initial: false,
    only_in: Some("stringify"),
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn EscapedJsonStringifierEntry((): ()) -> ToolView<Codec> {
    ToolView::codec_checkbox(CodecCheckboxProps {
        description: Some(ToolKey::EscapedJsonStringifier.tool().description),
        mode_key: StorageKey::ESCAPED_JSON_MODE,
        modes: MODES,
        checkbox: &DOUBLE_ESCAPE,
    })
}

/// `main`'s `stringifyJson` with the box as it is.
fn stringify(source: &str, double_escape: &str) -> Result<String, String> {
    stringify_json(source, double_escape == CHECKED)
}

/// Parsing takes no choice: `main` shows the box only while stringifying.
fn parse(source: &str, _double_escape: &str) -> Result<String, String> {
    parse_stringified_json(source)
}

#[cfg(test)]
mod tests;
