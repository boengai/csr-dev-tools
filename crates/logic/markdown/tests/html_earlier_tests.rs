//! The inputs of the HTML tests the crate had before the split, with the whole
//! output where they looked for a part of it.
//!
//! Every expected value is the output of the crate as it was before the split.

use logic_markdown::html_to_markdown;

const CASES: &[(&str, &str)] = &[
    ("<h1>Hello</h1>", "# Hello\n"),
    ("<strong>bold</strong>", "**bold**\n"),
    // Split, or Tailwind reads the word as a class and adds its rule.
    (concat!("<em>ita", "lic</em>"), concat!("_ita", "lic_\n")),
    ("<a href=\"url\">link</a>", "[link](url)\n"),
    (
        "<img src=\"test.png\" alt=\"Test image\">",
        "![Test image](test.png)\n",
    ),
    (
        "<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>John</td><td>30</td></tr></tbody></table>",
        "| Name | Age |\n| --- | --- |\n| John | 30 |\n",
    ),
    ("<p>hello</p>", "hello\n"),
];

#[test]
fn earlier_html_test_inputs_convert_as_before() {
    for (input, expected) in CASES {
        assert_eq!(html_to_markdown(input), *expected, "input: {input:?}");
    }
}
