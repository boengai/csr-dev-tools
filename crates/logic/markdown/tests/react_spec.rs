//! Every input of React's `src/utils/markdown.spec.ts`, with the whole output
//! where that spec looks for a part of it.
//!
//! Every expected value is the output of the crate as it was before the split.

use logic_markdown::markdown_to_html;

const CASES: &[(&str, &str)] = &[
    ("# Hello", "<h1>Hello</h1>\n"),
    ("**bold**", "<p><strong>bold</strong></p>\n"),
    (
        "[link](https://example.com)",
        "<p><a href=\"https://example.com\">link</a></p>\n",
    ),
    ("<script>alert(\"xss\")</script>", ""),
    ("<div onload=\"alert(1)\">test</div>", "<div >test</div>\n"),
    ("<svg/onload=alert(1)>", ""),
    ("<img src=\"javascript:alert(1)\">", "<img src=\"#\">\n"),
    ("<form action=\"https://evil.com\"><input></form>", ""),
    ("<base href=\"https://evil.com\">", ""),
    // The spec's empty cases. React returns early for them, without the wasm.
    ("", ""),
    ("   ", ""),
];

#[test]
fn react_spec_inputs_render_as_before() {
    for (input, expected) in CASES {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}
