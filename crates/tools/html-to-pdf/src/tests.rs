//! What the Tool hands the kit, and what its conversion makes of HTML. The
//! kit's own tests cover what it does with them.

use super::*;

fn markdown(html: &str) -> String {
    (HTML_TO_PDF.to_markdown)(html).unwrap()
}

#[test]
fn the_entry_returns_the_kits_view() {
    assert!(HtmlToPdfEntry(()).into_element().is_ok());
}

/// The journeys find the editor and the download by these, and a visitor's
/// source saved by `main` is read from the same key.
#[test]
fn the_tool_is_named_as_main_names_it() {
    let tool = HTML_TO_PDF;
    assert_eq!(tool.tool.as_str(), "html-to-pdf");
    assert_eq!(tool.storage_key.as_str(), "csr-dev-tools-html-to-pdf");
    assert_eq!(tool.source_label, "HTML Input");
    assert_eq!(tool.source_name, "html-to-pdf-source");
    assert_eq!(
        tool.placeholder,
        "<h1>Document Title</h1>\n<p>Write <strong>HTML</strong> here...</p>"
    );
    assert_eq!(tool.filename_slug, "html");
}

#[test]
fn the_html_is_compiled_as_the_markdown_it_says() {
    assert_eq!(
        markdown(HTML_TO_PDF.placeholder),
        "# Document Title\n\nWrite **HTML** here...\n"
    );
}

/// The kit shows no PDF for these, as `main`: there is nothing to compile.
#[test]
fn html_that_says_nothing_becomes_blank_markdown() {
    for html in ["<p></p>", "<!-- note -->", "<script>alert(1)</script>"] {
        assert_eq!(markdown(html).trim(), "", "{html}");
    }
}

/// `main`'s `pdf.dom.spec.ts`: of the links in HTML, only the safe ones reach
/// the PDF. The conversion keeps each as a Markdown link; `logic-pdf`, in the
/// worker, drops by scheme, and its tests hold that. It is not a dependency here,
/// which would put Typst in `app`'s tree.
#[test]
fn a_link_stays_a_markdown_link_for_the_compiler_to_judge() {
    let html = "<p><a href=\"javascript:alert(1)\">js</a> <a href=\"data:text/html,x\">data</a> \
                <a href=\" JavaScript:alert(1)\">mixed</a> \
                <a href=\"https://example.com/ok\">ok</a></p>";
    assert_eq!(
        markdown(html),
        "[js](javascript:alert(1)) [data](data:text/html,x) [mixed]( JavaScript:alert(1)) \
         [ok](https://example.com/ok)\n"
    );
}
