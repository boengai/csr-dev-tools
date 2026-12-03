//! CSS Formatter, `main`'s `src/components/feature/code/CssFormatter.tsx`: a
//! stylesheet beautified, indented two spaces, four spaces or a tab, or
//! minified. It saves its source and its Mode and Indent, as `main` does.

use logic_formatter::css;
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{BeautifyFirst, Format, TransformerFormatterShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    CssFormatter,
    extern "css_formatter" fn CssFormatterEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssFormatterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_formatter_saved::<BeautifyFirst>(
        TransformerFormatterShellProps {
            title: ToolKey::CssFormatter.tool().name.to_owned(),
            description: Some(ToolKey::CssFormatter.tool().description.to_owned()),
            trigger_label: "Format",
            source_label: "CSS Input".to_owned(),
            source_placeholder: "body { color: red; margin: 0; }".to_owned(),
            result_label: "Result",
            result_placeholder: "Paste CSS to format or minify it".to_owned(),
            note: None,
            compute: COMPUTE,
        },
        StorageKey::CSS_FORMATTER,
    )
}

/// What the entry runs: the source formatted as the selects say.
const COMPUTE: fn(&str, &str) -> Result<String, String> =
    |source, chosen| Ok(format(source, chosen));

/// The source beautified or minified as the selects say. The formatter has no
/// failure: any text is a stylesheet to it (`main`'s "Unable to format CSS"
/// is for a failure that cannot happen).
fn format(source: &str, chosen: &str) -> String {
    match Format::of(chosen) {
        Format::Beautify { width, tabs } => css::format(source, width, tabs),
        Format::Minify => css::minify(source),
    }
}

#[cfg(test)]
mod tests;
