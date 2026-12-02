//! String Escape/Unescape, `main`'s
//! `src/components/feature/text/StringEscapeUnescape.tsx`: text escaped for
//! HTML, JavaScript, JSON, a URL or XML, and escaped text turned back. It
//! saves its mode, and each mode's source; the format, a select in the controls
//! row in either mode, is not saved, as on `main`.

use logic_string_escape::{Format, escape, unescape};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{ChosenMode, CodecSelect, CodecSelectProps, SelectChoice};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    StringEscapeUnescape,
    extern "string_escape_unescape" fn StringEscapeUnescapeEntry() -> ToolView<Codec>
);

const MODES: &[ChosenMode] = &[
    ChosenMode {
        key: "escape",
        label: "Escape",
        source_label: "Text Input",
        source_placeholder: "<a href=\"x\">Tom & \"Jerry\"</a>",
        result_label: "Escaped Output",
        result_placeholder: "Enter text to escape it for the selected format",
        source_key: Some(StorageKey::STRING_ESCAPE_ESCAPE_SOURCE),
        convert: escape_text,
    },
    ChosenMode {
        key: "unescape",
        label: "Unescape",
        source_label: "Escaped Input",
        source_placeholder: "&lt;a href=&quot;x&quot;&gt;Tom &amp; &quot;Jerry&quot;&lt;/a&gt;",
        result_label: "Unescaped Output",
        result_placeholder: "Paste escaped text to turn it back into plain text",
        source_key: Some(StorageKey::STRING_ESCAPE_UNESCAPE_SOURCE),
        convert: unescape_text,
    },
];

const FORMAT: CodecSelect = CodecSelect {
    name: "Escape format",
    options: &[
        SelectChoice {
            value: "html",
            label: "HTML",
        },
        SelectChoice {
            value: "javascript",
            label: "JavaScript",
        },
        SelectChoice {
            value: "json",
            label: "JSON",
        },
        SelectChoice {
            value: "url",
            label: "URL",
        },
        SelectChoice {
            value: "xml",
            label: "XML",
        },
    ],
    initial: "html",
    only_in: None,
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn StringEscapeUnescapeEntry((): ()) -> ToolView<Codec> {
    ToolView::codec_select(CodecSelectProps {
        description: Some(ToolKey::StringEscapeUnescape.tool().description),
        mode_key: StorageKey::STRING_ESCAPE_MODE,
        modes: MODES,
        select: &FORMAT,
    })
}

/// `main`'s `EscapeMode` for the value of the select.
fn format_of(value: &str) -> Format {
    match value {
        "javascript" => Format::JavaScript,
        "json" => Format::Json,
        "url" => Format::Url,
        "xml" => Format::Xml,
        _ => Format::Html,
    }
}

fn escape_text(source: &str, format: &str) -> Result<String, String> {
    convert(Direction::Escape, source, format)
}

fn unescape_text(source: &str, format: &str) -> Result<String, String> {
    convert(Direction::Unescape, source, format)
}

#[derive(Clone, Copy)]
enum Direction {
    Escape,
    Unescape,
}

/// `main`'s `compute`: the source in the chosen format, and, whatever the
/// format said, the one message for a failure.
fn convert(direction: Direction, source: &str, format: &str) -> Result<String, String> {
    let format = format_of(format);
    match direction {
        Direction::Escape => Ok(escape(source, format)),
        Direction::Unescape => unescape(source, format)
            .map_err(|_| "Unable to unescape — input contains invalid sequences".to_owned()),
    }
}

#[cfg(test)]
mod tests;
