//! Markdown Preview, `main`'s `src/components/feature/code/MarkdownPreview.tsx`:
//! Markdown on the left and its HTML on a dark pane on the right, as you type.
//! It saves nothing, as `main` does not (`persistInput={false}`).
//!
//! The Markdown is rendered by [`logic_markdown`], which is the `markdown` wasm
//! package of `main`. Its HTML is not safe to insert into a page: raw HTML
//! blocks pass through a sanitiser that works on text, and that is why the
//! output is never inserted as it is. This Tool's `compute` hands the HTML over
//! unsanitised, and the shell sanitises it through the `DOMPurify` bridge,
//! then draws it in a shadow root, so that a `<style>` in the Markdown styles
//! the preview and not the page. Copy takes exactly what is shown, the
//! sanitised HTML, as `main`'s does.

use logic_markdown::markdown_to_html;
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerMarkupShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    MarkdownPreview,
    extern "markdown_preview" fn MarkdownPreviewEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn MarkdownPreviewEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code(TransformerMarkupShellProps {
        title: "Markdown Preview".to_owned(),
        description: Some(ToolKey::MarkdownPreview.tool().description.to_owned()),
        trigger_label: "Preview",
        source_label: "Markdown Input".to_owned(),
        source_placeholder: "# Hello World\n\nWrite **markdown** here...".to_owned(),
        result_label: "HTML Preview".to_owned(),
        result_placeholder: "Write Markdown on the left to preview it here".to_owned(),
        compute: |source| Ok(rendered(source)),
    })
}

/// The HTML of the Markdown, as `main`'s `renderMarkdown` writes it. The shell
/// calls this only for a source that is not blank. Rendering cannot fail, so
/// the Tool has no error to narrate.
fn rendered(source: &str) -> String {
    markdown_to_html(source)
}

#[cfg(test)]
mod tests;
