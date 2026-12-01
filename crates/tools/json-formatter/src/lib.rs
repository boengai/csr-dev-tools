//! JSON Formatter, `main`'s `src/components/feature/data/JsonFormatter.tsx`: a
//! JSON text, indented two spaces, in the status slot's company when it does
//! not parse. It saves its source, as `main` does.

use logic_json_tools::{format_json, get_json_parse_error};
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerTextShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JsonFormatter,
    extern "json_formatter" fn JsonFormatterEntry() -> ToolView<Transformer>
);

/// What `main` indents by: it has no control for it.
const INDENT: u32 = 2;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonFormatterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_saved(
        TransformerTextShellProps {
            title: ToolKey::JsonFormatter.tool().name.to_owned(),
            description: Some(ToolKey::JsonFormatter.tool().description.to_owned()),
            trigger_label: "Format",
            source_label: "JSON Input".to_owned(),
            source_placeholder: r#"{"name":"John","age":30,"tags":["dev","tools"]}"#.to_owned(),
            result_label: "Formatted JSON".to_owned(),
            result_placeholder: "Paste JSON to format it".to_owned(),
            compute: format,
        },
        StorageKey::JSON_FORMATTER,
    )
}

/// The source formatted, or why it is not JSON: `main` reads the parse error
/// first, and only a text that parses reaches the formatter.
fn format(source: &str) -> Result<String, String> {
    if let Some(reason) = get_json_parse_error(source) {
        return Err(format!("Invalid JSON: {reason}"));
    }
    format_json(source, INDENT).map_err(|_| "Unable to format JSON".to_owned())
}

#[cfg(test)]
mod tests;
