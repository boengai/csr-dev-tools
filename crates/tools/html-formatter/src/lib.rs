//! HTML Formatter, `main`'s `src/components/feature/code/HtmlFormatter.tsx`:
//! markup beautified, indented two spaces, four spaces or a tab, or minified.
//! It saves its source and its Mode and Indent, as `main` does. Its output is
//! text in the code field: nothing in it is ever rendered as markup.

use logic_formatter::html;
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{BeautifyFirst, Format, TransformerFormatterShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    HtmlFormatter,
    extern "html_formatter" fn HtmlFormatterEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HtmlFormatterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_formatter_saved::<BeautifyFirst>(
        TransformerFormatterShellProps {
            title: ToolKey::HtmlFormatter.tool().name.to_owned(),
            description: Some(ToolKey::HtmlFormatter.tool().description.to_owned()),
            trigger_label: "Format",
            source_label: "HTML Input".to_owned(),
            source_placeholder: "<div><p>Hello World</p></div>".to_owned(),
            result_label: "Result",
            result_placeholder: "Paste HTML to format or minify it".to_owned(),
            note: None,
            compute: COMPUTE,
        },
        StorageKey::HTML_FORMATTER,
    )
}

/// What the entry runs: the source formatted as the selects say.
const COMPUTE: fn(&str, &str) -> Result<String, String> =
    |source, chosen| Ok(format(source, chosen));

/// The source beautified or minified as the selects say. The formatter has no
/// failure: any text is markup to it (`main`'s "Unable to format HTML" is for a
/// failure that cannot happen).
fn format(source: &str, chosen: &str) -> String {
    match Format::of(chosen) {
        Format::Beautify { width, tabs } => html::format(source, width, tabs),
        Format::Minify => html::minify(source),
    }
}

#[cfg(test)]
mod tests;
