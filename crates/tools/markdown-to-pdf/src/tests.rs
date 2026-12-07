//! What the Tool hands the kit. The kit's own tests cover what it does with it.

use super::*;

#[test]
fn the_entry_returns_the_kits_view() {
    assert!(MarkdownToPdfEntry(()).into_element().is_ok());
}

/// The journeys find the editor and the download by these, and a visitor's
/// source saved by `main` is read from the same key.
#[test]
fn the_tool_is_named_as_main_names_it() {
    let tool = MARKDOWN_TO_PDF;
    assert_eq!(tool.tool.as_str(), "markdown-to-pdf");
    assert_eq!(tool.storage_key.as_str(), "csr-dev-tools-markdown-to-pdf");
    assert_eq!(tool.source_label, "Markdown Input");
    assert_eq!(tool.source_name, "markdown-to-pdf-source");
    assert_eq!(
        tool.placeholder,
        "# Document Title\n\nWrite **markdown** here..."
    );
    assert_eq!(tool.filename_slug, "markdown");
}

#[test]
fn the_source_is_the_markdown_that_is_compiled() {
    let source = "  # Title\r\n\n<b>raw</b> [x](javascript:y) \u{feff}";
    assert_eq!((MARKDOWN_TO_PDF.to_markdown)(source), Ok(source.to_owned()));
}
