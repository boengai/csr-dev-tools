//! HTML Entity Converter, `main`'s
//! `src/components/feature/data/HtmlEntityConverter.tsx`: text encoded as
//! HTML entities, named or numeric, and entities decoded back to text. It
//! saves its mode, and each mode's source; the choice of named or numeric,
//! which shows only while encoding, is not saved, as on `main`.

use logic_html_entity::{EncodeMode, decode, encode};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{ChosenMode, CodecSelect, CodecSelectProps, SelectChoice};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    HtmlEntityConverter,
    extern "html_entity_converter" fn HtmlEntityConverterEntry() -> ToolView<Codec>
);

const MODES: &[ChosenMode] = &[
    ChosenMode {
        key: "encode",
        label: "Encode HTML Entities",
        source_label: "Text Input",
        source_placeholder: "<div class=\"hello\">&copy; 2024</div>",
        result_label: "Encoded Output",
        result_placeholder: "Enter text to encode it as HTML entities",
        source_key: Some(StorageKey::HTML_ENTITY_ENCODE_SOURCE),
        convert: encode_text,
    },
    ChosenMode {
        key: "decode",
        label: "Decode HTML Entities",
        source_label: "HTML Entity Input",
        source_placeholder: "&lt;div&gt;&amp;copy; 2024&lt;/div&gt;",
        result_label: "Decoded Output",
        result_placeholder: "Paste HTML entities to decode them",
        source_key: Some(StorageKey::HTML_ENTITY_DECODE_SOURCE),
        convert: decode_text,
    },
];

const ENTITY_MODE: CodecSelect = CodecSelect {
    name: "Entity encoding mode",
    options: &[
        SelectChoice {
            value: "named",
            label: "Named Entities",
        },
        SelectChoice {
            value: "numeric",
            label: "Numeric Entities",
        },
    ],
    initial: "named",
    only_in: Some("encode"),
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HtmlEntityConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec_select(CodecSelectProps {
        description: Some(ToolKey::HtmlEntityConverter.tool().description),
        mode_key: StorageKey::HTML_ENTITY_MODE,
        modes: MODES,
        select: &ENTITY_MODE,
    })
}

/// `main`'s `encodeHtmlEntities` with the entity mode chosen. Any value but
/// `"numeric"` is the named form, which is `main`'s own reading of it.
fn encode_text(source: &str, entity_mode: &str) -> Result<String, String> {
    let mode = if entity_mode == "numeric" {
        EncodeMode::Numeric
    } else {
        EncodeMode::Named
    };
    encode(source, mode).map_err(|error| error.to_string())
}

/// Decoding takes no choice: `main` shows the select only while encoding.
fn decode_text(source: &str, _entity_mode: &str) -> Result<String, String> {
    decode(source).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
