//! YAML Formatter, `main`'s `src/components/feature/data/YamlFormatter.tsx`:
//! YAML read and written out again, indented two spaces or four, with its keys
//! in source order or sorted. It saves its source, indent and Sort Keys box, as
//! `main` does. A source that is not YAML is refused in the status slot with
//! `main`'s `Invalid YAML: <reason>`, and the parser's own limits (depth, size,
//! aliases) refuse a source that would take too long or too much memory. Its
//! output is text in the code field: nothing in it is ever rendered as markup.

mod fields;

use logic_parsers::{format_yaml, get_yaml_parse_error};
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::codec::SelectChoice;
use ui::shells::transformer::{
    Picked, RowCheck, RowSelect, SelectCheck, TransformerSelectCheckShellProps,
};

use fields::Fields;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    YamlFormatter,
    extern "yaml_formatter" fn YamlFormatterEntry() -> ToolView<Transformer>
);

/// The Indent select, then the Sort Keys box: `main`'s order and labels.
const CONTROLS: SelectCheck = SelectCheck {
    select: RowSelect {
        label: "Indent",
        options: &[
            SelectChoice {
                value: "2",
                label: "2 spaces",
            },
            SelectChoice {
                value: "4",
                label: "4 spaces",
            },
        ],
        initial: "2",
        only_while: None,
    },
    check: RowCheck {
        label: "Sort Keys",
        id: "yaml-sort-keys",
    },
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn YamlFormatterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_select_check_saved::<Fields>(
        TransformerSelectCheckShellProps {
            title: ToolKey::YamlFormatter.tool().name.to_owned(),
            description: Some(ToolKey::YamlFormatter.tool().description.to_owned()),
            trigger_label: "Format",
            source_label: "YAML Input".to_owned(),
            source_placeholder: "name: John\nage: 30\ntags:\n  - dev\n  - tools".to_owned(),
            result_label: "Formatted YAML",
            result_placeholder: "Paste YAML to format it".to_owned(),
            controls: CONTROLS,
            compute: format,
        },
        StorageKey::YAML_FORMATTER,
    )
}

/// The indent `main` formats with when the select holds none: two spaces.
const DEFAULT_INDENT: u8 = 2;

/// What `main`'s `compute` answers when the source parses but cannot be written
/// out (an indent the writer refuses).
const UNABLE: &str = "Unable to format YAML";

/// What the writer says when the text it would write passes its limit. `main`
/// has no limit there and runs out of memory; the Tool names the reason.
const TOO_LARGE: &str = "Output is too large";

/// The source written out with the indent and the Sort Keys box the row holds.
/// `main` asks for the parse error first and formats after, so a source that
/// does not parse is `Invalid YAML: <reason>` whatever else is wrong; a
/// failure of the writer for a source that does parse is `Unable to format
/// YAML`, or the writer's own `Output is too large …` when the text would pass
/// its limit. The parse error is asked for only after the writer has failed,
/// which answers the same without parsing a source twice.
fn format(source: &str, chosen: &str) -> Result<String, String> {
    let picked = Picked::of(chosen);
    let indent = picked.option().parse().unwrap_or(u32::from(DEFAULT_INDENT));
    format_yaml(source, indent, picked.is_on(0)).map_err(|error| {
        match get_yaml_parse_error(source) {
            Some(reason) => format!("Invalid YAML: {reason}"),
            None if error.starts_with(TOO_LARGE) => error,
            None => UNABLE.to_owned(),
        }
    })
}

#[cfg(test)]
mod tests;
