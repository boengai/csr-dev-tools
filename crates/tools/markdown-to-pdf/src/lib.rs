//! Markdown to PDF, `main`'s `src/components/feature/code/MarkdownToPdf.tsx`:
//! Markdown typed into an editor, the pages Typst sets it on previewed beside
//! it, and the PDF to download. It is a `custom` Tool (ADR-0027), and it saves
//! its source, as `main` does.
//!
//! The Tool is the markup-to-PDF kit (`ui::kits::markup_to_pdf`). The Typst
//! worker takes Markdown, so the source is compiled as it is typed.

use registry::{StorageKey, ToolKey};
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::kits::markup_to_pdf::MarkupToPdfProps;

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    MarkdownToPdf,
    extern "markdown_to_pdf" fn MarkdownToPdfEntry() -> ToolView<Custom>
);

/// What `main` hands its `MarkupToPdfShell`.
const MARKDOWN_TO_PDF: MarkupToPdfProps = MarkupToPdfProps {
    tool: ToolKey::MarkdownToPdf,
    storage_key: StorageKey::MARKDOWN_TO_PDF,
    source_label: "Markdown Input",
    source_name: "markdown-to-pdf-source",
    placeholder: "# Document Title\n\nWrite **markdown** here...",
    filename_slug: "markdown",
    to_markdown: |markdown| Ok(markdown.to_owned()),
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn MarkdownToPdfEntry((): ()) -> ToolView<Custom> {
    ToolView::markup_to_pdf(MARKDOWN_TO_PDF)
}

#[cfg(test)]
mod tests;
