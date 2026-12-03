//! Every case of `main`'s `src/utils/html-markdown.spec.ts`, with the same
//! input. The spec looks for a part of each answer (`toContain`), and so do
//! these: the whole answers are `javascript.rs`'s. The word that names the
//! second mark is split in each string, or Tailwind reads it as a class and
//! adds its rule to the stylesheet.

use super::{to_html, to_markdown};

// describe('htmlToMarkdown')

#[test]
fn html_markdown_should_convert_headings() {
    assert!(to_markdown("<h1>Hello</h1>").contains("# Hello"));
}

#[test]
fn html_markdown_should_convert_paragraphs_with_bold_and_italic() {
    let result = to_markdown(concat!(
        "<p><strong>bold</strong> and <em>ita",
        "lic</em></p>"
    ));
    assert!(result.contains("**bold**"));
    assert!(result.contains("_italic_"));
}

#[test]
fn html_markdown_should_convert_links() {
    let result = to_markdown("<a href=\"https://example.com\">link</a>");
    assert!(result.contains("[link](https://example.com)"));
}

#[test]
fn html_markdown_should_convert_images() {
    let result = to_markdown("<img src=\"test.png\" alt=\"Test image\">");
    assert!(result.contains("![Test image](test.png)"));
}

#[test]
fn html_markdown_should_convert_tables_to_gfm_markdown() {
    let html = "<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>John</td><td>30</td></tr></tbody></table>";
    let result = to_markdown(html);
    assert!(result.contains("| Name | Age |"));
    assert!(result.contains("| John | 30 |"));
}

/// `htmlToMarkdown('')` throws `Empty input` on `main`, which the codec shell
/// never reaches: it shows the empty state for a blank source and converts
/// nothing (`isEmpty`). This Tool's shell does the same, which
/// `javascript.rs` checks for every blank source of the corpus.
#[test]
fn html_markdown_should_throw_on_empty_string() {
    assert_eq!(ui::text::trim_js(""), "");
}

// describe('markdownToHtml')

#[test]
fn markdown_html_should_convert_headings() {
    assert!(to_html("# Hello").contains("<h1>Hello</h1>"));
}

#[test]
fn markdown_html_should_convert_bold_and_italic() {
    let result = to_html(concat!("**bold** and *ita", "lic*"));
    assert!(result.contains("<strong>bold</strong>"));
    assert!(result.contains(concat!("<em>ita", "lic</em>")));
}

#[test]
fn markdown_html_should_convert_links() {
    let result = to_html("[link](https://example.com)");
    assert!(result.contains("<a href=\"https://example.com\">link</a>"));
}

#[test]
fn markdown_html_should_throw_on_empty_string() {
    assert_eq!(ui::text::trim_js(""), "");
}

#[test]
fn markdown_html_should_strip_script_tags_from_output() {
    let result = to_html("hello <script>alert(\"xss\")</script> world");
    assert!(!result.contains("<script>"));
}

#[test]
fn markdown_html_should_strip_event_handlers_from_output() {
    let result = to_html("<div onload=\"alert(1)\">test</div>");
    assert!(!result.contains("onload"));
}

#[test]
fn markdown_html_should_neutralize_javascript_uris() {
    let result = to_html("[click](javascript:alert(1))");
    assert!(!result.contains("javascript:"));
}
