//! HTML to PDF, `main`'s `src/components/feature/code/HtmlToPdf.tsx`: HTML typed
//! into an editor, the pages Typst sets it on previewed beside it, and the PDF
//! to download. It is a `custom` Tool (ADR-0027), and it saves its source, as
//! `main` does.
//!
//! The Tool is the markup-to-PDF kit (`ui::kits::markup_to_pdf`). The Typst
//! worker takes Markdown, so the HTML is turned into Markdown on the page, by
//! `logic-markdown`, the crate that `main`'s `markdown` wasm became
//! (ADR-0035 §5). What the Markdown cannot say is not in the PDF.

use registry::{StorageKey, ToolKey};
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::kits::markup_to_pdf::MarkupToPdfProps;

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    HtmlToPdf,
    extern "html_to_pdf" fn HtmlToPdfEntry() -> ToolView<Custom>
);

/// What `main` hands its `MarkupToPdfShell`.
const HTML_TO_PDF: MarkupToPdfProps = MarkupToPdfProps {
    tool: ToolKey::HtmlToPdf,
    storage_key: StorageKey::HTML_TO_PDF,
    source_label: "HTML Input",
    source_name: "html-to-pdf-source",
    placeholder: "<h1>Document Title</h1>\n<p>Write <strong>HTML</strong> here...</p>",
    filename_slug: "html",
    to_markdown: |html| Ok(logic_markdown::html_to_markdown(html)),
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HtmlToPdfEntry((): ()) -> ToolView<Custom> {
    ToolView::markup_to_pdf(HTML_TO_PDF)
}

#[cfg(test)]
mod tests;
