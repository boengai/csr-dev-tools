//! HTML ↔ Markdown, `main`'s `src/components/feature/data/HtmlToMarkdownConverter.tsx`:
//! HTML written as Markdown, and Markdown written as HTML. It saves its mode,
//! and each mode's source.
//!
//! Both conversions are the `markdown` wasm package's on `main`, which
//! `logic-markdown` is. The result of either is shown as text, in the output
//! pane: the HTML that Markdown → HTML writes is never put into the page, and
//! the HTML pasted for HTML → Markdown is only read, so neither can run.
//! `main` gives a conversion no error to narrate, since the shell narrates only
//! a mode that names a `sourceFormat`, and neither of these does.

use logic_markdown::{html_to_markdown, markdown_to_html};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{CodecMode, CodecProps};

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    HtmlToMarkdownConverter,
    extern "html_to_markdown_converter" fn HtmlToMarkdownConverterEntry() -> ToolView<Codec>
);

/// HTML → Markdown is the first mode, as it is on `main`.
const MODES: &[CodecMode] = &[
    CodecMode {
        key: "html-to-markdown",
        label: "HTML → Markdown",
        source_label: "HTML Input",
        source_placeholder: "<h1>Hello</h1>\n<p>This is <strong>bold</strong> text.</p>",
        result_label: "Markdown Output",
        result_placeholder: "Paste HTML to convert it to Markdown",
        source_key: Some(StorageKey::HTML_TO_MARKDOWN_SOURCE),
        convert: html_to_markdown_text,
    },
    CodecMode {
        key: "markdown-to-html",
        label: "Markdown → HTML",
        source_label: "Markdown Input",
        source_placeholder: "# Hello\n\nThis is **bold** text.",
        result_label: "HTML Output",
        result_placeholder: "Write Markdown to convert it to HTML",
        source_key: Some(StorageKey::MARKDOWN_TO_HTML_SOURCE),
        convert: markdown_to_html_text,
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HtmlToMarkdownConverterEntry((): ()) -> ToolView<Codec> {
    ToolView::codec(CodecProps {
        description: Some(ToolKey::HtmlToMarkdownConverter.tool().description),
        mode_key: StorageKey::HTML_TO_MARKDOWN_MODE,
        modes: MODES,
    })
}

/// The HTML as Markdown.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn html_to_markdown_text(source: &str) -> Result<String, String> {
    Ok(html_to_markdown(source))
}

/// The Markdown as HTML.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn markdown_to_html_text(source: &str) -> Result<String, String> {
    Ok(markdown_to_html(source))
}

#[cfg(test)]
mod tests;
