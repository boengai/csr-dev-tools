//! JSON ↔ XML, `main`'s `src/components/feature/data/JsonToXmlConverter.tsx`:
//! an XML element read as JSON, and a JSON object written as XML. It saves its
//! mode, and each mode's source.
//!
//! `main`'s codec shell names a failed conversion by the format of the source:
//! when the source does not parse, the message is `Invalid XML: <reason>` or
//! `Invalid JSON: <reason>`, and any other message flows through as it is.

use logic_json_tools::get_json_parse_error;
use logic_parsers::{get_xml_parse_error, json_to_xml, xml_to_json};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    JsonToXmlConverter,
    extern "json_to_xml_converter" fn JsonToXmlConverterEntry() -> ToolView<Codec>
);

/// XML → JSON is the first mode, as it is on `main`.
const MODES: &[CodecMode] = &[
    CodecMode {
        key: "xml-to-json",
        label: "XML → JSON",
        source_label: "XML Input",
        source_placeholder: "<root>\n  <name>John</name>\n  <age>30</age>\n</root>",
        result_label: "JSON Output",
        result_placeholder: "Paste XML to convert it to JSON",
        source_key: Some(StorageKey::XML_TO_JSON_SOURCE),
        convert: xml_to_json_text,
    },
    CodecMode {
        key: "json-to-xml",
        label: "JSON → XML",
        source_label: "JSON Input",
        source_placeholder: "{\n  \"root\": {\n    \"name\": \"John\",\n    \"age\": 30\n  }\n}",
        result_label: "XML Output",
        result_placeholder: "Paste JSON to convert it to XML",
        source_key: Some(StorageKey::JSON_TO_XML_SOURCE),
        convert: json_to_xml_text,
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonToXmlConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::JsonToXmlConverter.tool().description),
        mode_key: StorageKey::JSON_TO_XML_MODE,
        modes: MODES,
    })
}

/// The XML as JSON.
fn xml_to_json_text(source: &str) -> Result<String, String> {
    xml_to_json(source).map_err(|error| narrate("XML", get_xml_parse_error(source), error))
}

/// The JSON object as XML.
fn json_to_xml_text(source: &str) -> Result<String, String> {
    json_to_xml(source).map_err(|error| narrate("JSON", get_json_parse_error(source), error))
}

/// `Invalid <format>: <reason>` when the source does not parse, else the
/// conversion's own message.
fn narrate(format: &str, parse_error: Option<String>, error: String) -> String {
    parse_error.map_or(error, |reason| format!("Invalid {format}: {reason}"))
}

#[cfg(test)]
mod tests;
