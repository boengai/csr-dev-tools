//! JavaScript Minifier, `main`'s
//! `src/components/feature/code/JavaScriptMinifier.tsx`: a script minified, or
//! beautified indented two spaces, four spaces or a tab, with a note of the
//! bytes saved. It saves its source and its Mode and Indent, as `main` does,
//! and opens in Minify.

use logic_formatter::js;
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Format, MinifyFirst, TransformerFormatterShellProps};

mod savings;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JavascriptMinifier,
    extern "javascript_minifier" fn JavascriptMinifierEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JavascriptMinifierEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_formatter_saved::<Opening>(props(), StorageKey::JAVASCRIPT_MINIFIER)
}

/// The mode the Tool opens in, which the Mode select lists first: Minify.
type Opening = MinifyFirst;

/// What the entry hands its shell: the labels, the `compute` and the note.
fn props() -> TransformerFormatterShellProps {
    TransformerFormatterShellProps {
        title: ToolKey::JavascriptMinifier.tool().name.to_owned(),
        description: Some(ToolKey::JavascriptMinifier.tool().description.to_owned()),
        trigger_label: "Minify / Beautify",
        source_label: "JavaScript Input".to_owned(),
        source_placeholder: "function hello() { return 'world'; }".to_owned(),
        result_label: "Result",
        result_placeholder: "Paste JavaScript to minify or beautify it".to_owned(),
        note: Some(savings::note),
        compute: COMPUTE,
    }
}

/// What the entry runs: the source minified or beautified as the selects say.
const COMPUTE: fn(&str, &str) -> Result<String, String> =
    |source, chosen| Ok(format(source, chosen));

/// The source minified or beautified as the selects say. The formatter has no
/// failure: any text is a script to it (`main`'s "Unable to process
/// JavaScript" is for a failure that cannot happen).
fn format(source: &str, chosen: &str) -> String {
    match Format::of(chosen) {
        Format::Beautify { width, tabs } => js::format(source, width, tabs),
        Format::Minify => js::minify(source),
    }
}

#[cfg(test)]
mod tests;
