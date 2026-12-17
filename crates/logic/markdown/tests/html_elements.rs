//! HTML elements, as whole Markdown outputs.
//!
//! Every expected value is the output of the crate as it was before the split.

use logic_markdown::html_to_markdown;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(html_to_markdown(input), *expected, "input: {input:?}");
    }
}

#[test]
fn blank_input_converts_to_nothing() {
    check(BLANK_INPUT_CONVERTS_TO_NOTHING);
}

const BLANK_INPUT_CONVERTS_TO_NOTHING: &[(&str, &str)] =
    &[("", ""), ("   \n  ", ""), ("<div> </div>", "")];

#[test]
fn headings() {
    check(HEADINGS);
}

const HEADINGS: &[(&str, &str)] = &[
    ("<h1>a</h1>", "# a\n"),
    ("<h2>a</h2>", "## a\n"),
    ("<h3>a</h3>", "### a\n"),
    ("<h4>a</h4>", "#### a\n"),
    ("<h5>a</h5>", "##### a\n"),
    ("<h6>a</h6>", "###### a\n"),
    ("<h7>a</h7>", "a\n"),
    ("<h1>a</h1><h2>b</h2>", "# a\n\n## b\n"),
    ("x<h1>a</h1>y", "x\n\n# a\n\ny\n"),
    ("<h1>\n  a  <em>b</em>\n</h1>", "#  a _b_\n"),
];

#[test]
fn paragraphs_and_breaks() {
    check(PARAGRAPHS_AND_BREAKS);
}

const PARAGRAPHS_AND_BREAKS: &[(&str, &str)] = &[
    ("<p>a</p><p>b</p>", "a\n\nb\n"),
    ("x<p>a</p>y", "x\n\na\n\ny\n"),
    ("<p>a<br>b</p>", "a\nb\n"),
    ("a<br/><br/><br/>b", "a\n\nb\n"),
    ("a<hr>b", "a\n\n---\nb\n"),
    ("<hr><hr>", "---\n\n---\n"),
    ("<p></p>", ""),
    ("x\n<p>a</p>", "x\n\na\n"),
    ("<p>a  \n\t b</p>", "a b\n"),
    (
        "a\u{a0}\u{a0}b\u{2028}c\u{b}d\u{c}e",
        "a\u{a0}\u{a0}b\u{2028}c\u{b}d e\n",
    ),
];

#[test]
fn emphasis_and_strikethrough() {
    check(EMPHASIS_AND_STRIKETHROUGH);
}

const EMPHASIS_AND_STRIKETHROUGH: &[(&str, &str)] = &[
    (
        "<strong>a</strong> <b>b</b> <em>c</em> <i>d</i> <del>e</del> <s>f</s>",
        "**a** **b** _c_ _d_ ~~e~~ ~~f~~\n",
    ),
    ("<b><i>a</i></b>", "**_a_**\n"),
    ("<strong></strong>", "****\n"),
];

#[test]
fn links_and_images() {
    check(LINKS_AND_IMAGES);
}

const LINKS_AND_IMAGES: &[(&str, &str)] = &[
    ("<a href=\"u\">t</a>", "[t](u)\n"),
    ("<a>t</a>", "[t]()\n"),
    ("<a href=\"u\"><b>t</b></a>", "[**t**](u)\n"),
    ("<img src=\"s\" alt=\"a\">", "![a](s)\n"),
    ("<img alt=\"a\">", "![a]()\n"),
    ("<img src=\"s\">", "![](s)\n"),
    ("<img>", "![]()\n"),
    ("<a href=\"a&amp;b\">&amp;</a>", "[&](a&b)\n"),
    ("<img src=\"first\" src=\"second\">", "![](first)\n"),
];

#[test]
fn inline_code() {
    check(INLINE_CODE);
}

const INLINE_CODE: &[(&str, &str)] = &[
    ("<code>a  <b>b</b>\n c</code>", "`a  b\n c`\n"),
    ("<code></code>", "``\n"),
    ("x <code>&lt;p&gt;</code> y", "x `<p>` y\n"),
    ("<code><script>s</script></code>", "`s`\n"),
];

#[test]
fn code_blocks() {
    check(CODE_BLOCKS);
}

const CODE_BLOCKS: &[(&str, &str)] = &[
    (
        "<pre><code class=\"language-rust\">fn main() {\n    x  y\n}</code></pre>",
        "```rust\nfn main() {\n    x  y\n}\n```\n",
    ),
    (
        "<pre><code class=\"x language-rust\">a</code></pre>",
        "```\na\n```\n",
    ),
    ("<pre><code>a\n</code></pre>", "```\na\n```\n"),
    ("<pre>\n  a  b\n</pre>", "```\n\n  a  b\n```\n"),
    ("<pre></pre>", "```\n```\n"),
    ("<pre><code></code></pre>", "```\n```\n"),
    ("x<pre>a</pre>y", "x\n\n```\na\n```\ny\n"),
    (
        "<pre>dropped<code>a</code>dropped<code>b</code></pre>",
        "```\na\n```\n",
    ),
    (
        "<pre><span><code>a  b</code></span></pre>",
        "```\na  b\n```\n",
    ),
    (
        "<pre><code><code>a  b</code> <b>c  d</b></code></pre>",
        "```\na  b **c  d**\n```\n",
    ),
    ("<pre><p>a  b</p></pre>", "```\n\na  b\n\n```\n"),
    ("<pre><ul><li>a    b</li></ul></pre>", "```\n\n- a b\n```\n"),
    (
        "<pre><code class=\"language-\">a</code></pre>",
        "```\na\n```\n",
    ),
];

#[test]
fn containers_and_unknown_tags() {
    check(CONTAINERS_AND_UNKNOWN_TAGS);
}

const CONTAINERS_AND_UNKNOWN_TAGS: &[(&str, &str)] = &[
    ("<div><section><span>a</span></section></div>", "a\n"),
    ("<custom><wbr>a</custom>", "a\n"),
    (
        "<script>x</script><style>y</style><noscript>z</noscript>k",
        "k\n",
    ),
    ("<SCRIPT>x</SCRIPT>k", "k\n"),
    (
        "<html><head><title>t</title></head><body>b</body></html>",
        "tb\n",
    ),
];

#[test]
fn output_is_tidied() {
    check(OUTPUT_IS_TIDIED);
}

const OUTPUT_IS_TIDIED: &[(&str, &str)] = &[
    ("<p>a</p>\n\n\n\n<p>b</p>", "a\n\nb\n"),
    ("<pre>a\n\n\n\nb   \n</pre>", "```\na\n\nb\n```\n"),
    ("<div>a   </div><br><br><br><br>b", "a\n\nb\n"),
    ("<br><br>a<br><br>", "a\n"),
    ("<pre>  a</pre>", "```\n  a\n```\n"),
    ("<pre>x\n \n\t\ny\n\nz</pre>", "```\nx\n\ny\n\nz\n```\n"),
    ("a<ul></ul><hr>", "a\n\n---\n"),
];
