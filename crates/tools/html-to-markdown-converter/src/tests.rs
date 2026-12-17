//! What `main`'s `HtmlToMarkdownConverter.tsx` and the codec shell do with the
//! source, and the cases of `main`'s `src/utils/html-markdown.spec.ts`. The
//! conversions are the `markdown` wasm package's, which `javascript.rs`
//! compares with this Tool's, case by case.

use super::*;

mod bounds;
mod javascript;
mod spec;

fn to_markdown(source: &str) -> String {
    html_to_markdown_text(source).unwrap()
}

fn to_html(source: &str) -> String {
    markdown_to_html_text(source).unwrap()
}

// ---- the modes

#[test]
fn html_to_markdown_is_the_first_mode_as_on_main() {
    let labels: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        labels,
        [
            ("html-to-markdown", "HTML → Markdown"),
            ("markdown-to-html", "Markdown → HTML")
        ]
    );
}

#[test]
fn each_mode_names_its_panes_and_prompts_as_main_does() {
    let html_mode = &MODES[0];
    assert_eq!(html_mode.source_label, "HTML Input");
    assert_eq!(
        html_mode.source_placeholder,
        "<h1>Hello</h1>\n<p>This is <strong>bold</strong> text.</p>"
    );
    assert_eq!(html_mode.result_label, "Markdown Output");
    assert_eq!(
        html_mode.result_placeholder,
        "Paste HTML to convert it to Markdown"
    );
    let markdown_mode = &MODES[1];
    assert_eq!(markdown_mode.source_label, "Markdown Input");
    assert_eq!(
        markdown_mode.source_placeholder,
        "# Hello\n\nThis is **bold** text."
    );
    assert_eq!(markdown_mode.result_label, "HTML Output");
    assert_eq!(
        markdown_mode.result_placeholder,
        "Write Markdown to convert it to HTML"
    );
}

/// `main` saves a mode's source under `csr-dev-tools-<mode>-source`, and the
/// mode under `csr-dev-tools-html-to-markdown-mode`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-html-to-markdown-source"),
            Some("csr-dev-tools-markdown-to-html-source")
        ]
    );
    assert_eq!(
        StorageKey::HTML_TO_MARKDOWN_MODE.as_str(),
        "csr-dev-tools-html-to-markdown-mode"
    );
}

#[test]
fn the_placeholders_convert_into_each_other() {
    assert_eq!(
        to_markdown(MODES[0].source_placeholder),
        "# Hello\n\nThis is **bold** text.\n"
    );
    assert_eq!(
        to_html(MODES[1].source_placeholder),
        "<h1>Hello</h1>\n<p>This is <strong>bold</strong> text.</p>\n"
    );
}

#[test]
fn each_mode_converts_with_its_own_function() {
    assert_eq!((MODES[0].convert)("<b>a</b>").as_deref(), Ok("**a**\n"));
    assert_eq!(
        (MODES[1].convert)("**a**").as_deref(),
        Ok("<p><strong>a</strong></p>\n")
    );
}

/// `main` gives neither mode a `sourceFormat`, so nothing is narrated and no
/// source fails: any text is HTML, and any text is Markdown (the layout
/// contract's `never` fixture, `e2e/parity/layout-fixtures.ts`).
#[test]
fn no_source_fails() {
    for source in [
        "", "<", "<<<>>>", "**", "\u{0}", "&#xD800;", "```", "[a](", "<a",
    ] {
        for mode in MODES {
            assert!((mode.convert)(source).is_ok(), "{source:?} in {}", mode.key);
        }
    }
}

// ---- the journeys

/// `converts HTML to Markdown`, `data-tools-extended.spec.ts`: the fixture is
/// `dataConversionData.htmlForMd`.
#[test]
fn the_journeys_input_is_converted() {
    assert_eq!(
        to_markdown("<h1>Title</h1><p>Hello <strong>world</strong></p>"),
        "# Title\n\nHello **world**\n"
    );
}

// ---- round trip

#[test]
fn markdown_to_html_to_markdown_keeps_the_text() {
    let original = "# Title\n\nSome **bold** and _italic_ text.\n";
    assert_eq!(to_markdown(&to_html(original)), original);
}

// ---- the output is text

/// The result of Markdown → HTML is shown in the output pane as text. This is
/// what a script in the Markdown becomes: the output holds no `<script`, and
/// no handler or `javascript:` link, whichever way it is written.
#[test]
fn markdown_that_holds_a_script_is_converted_without_it() {
    for source in [
        "<script>alert(1)</script>",
        "<div onclick=\"alert(1)\">x</div>",
        "<img src=x onerror=alert(1)>",
        "<svg/onload=alert(1)>",
        "[x](javascript:alert(1))",
    ] {
        let html = to_html(source).to_ascii_lowercase();
        for bad in ["<script", "onclick", "onerror", "onload", "javascript:"] {
            assert!(!html.contains(bad), "{bad} in {html:?} for {source:?}");
        }
    }
}
