//! Markdown blocks, as whole HTML outputs.
//!
//! Every expected value is the output of the crate as it was before the split.

use logic_markdown::markdown_to_html;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}

#[test]
fn blank_input_renders_nothing() {
    check(BLANK_INPUT_RENDERS_NOTHING);
}

const BLANK_INPUT_RENDERS_NOTHING: &[(&str, &str)] = &[("", ""), ("   \n\t\n\n", "")];

#[test]
fn atx_headings() {
    check(ATX_HEADINGS);
}

const ATX_HEADINGS: &[(&str, &str)] = &[
    ("# a", "<h1>a</h1>\n"),
    ("## a", "<h2>a</h2>\n"),
    ("### a", "<h3>a</h3>\n"),
    ("#### a", "<h4>a</h4>\n"),
    ("##### a", "<h5>a</h5>\n"),
    ("###### a", "<h6>a</h6>\n"),
    ("####### a", "<p>####### a</p>\n"),
    ("#", "<h1></h1>\n"),
    ("##", "<h2></h2>\n"),
    ("#a", "<p>#a</p>\n"),
    ("#\ta", "<p>#\ta</p>\n"),
    ("# a #", "<h1>a</h1>\n"),
    ("  ## b ###  ", "<h2>b</h2>\n"),
    ("# a#b", "<h1>a#b</h1>\n"),
    ("# #", "<h1></h1>\n"),
    ("# a # b", "<h1>a # b</h1>\n"),
    (
        "# **a** `b`",
        "<h1><strong>a</strong> <code>b</code></h1>\n",
    ),
    ("    # indented still", "<h1>indented still</h1>\n"),
    ("é\n# 🎉", "<p>é</p>\n<h1>🎉</h1>\n"),
];

#[test]
fn thematic_breaks() {
    check(THEMATIC_BREAKS);
}

const THEMATIC_BREAKS: &[(&str, &str)] = &[
    ("---", "<hr />\n"),
    ("***", "<hr />\n"),
    ("___", "<hr />\n"),
    ("- - -", "<hr />\n"),
    ("* * *", "<hr />\n"),
    ("  ---  ", "<hr />\n"),
    ("-----", "<hr />\n"),
    ("--", "<p>--</p>\n"),
    ("**", "<p>**</p>\n"),
    ("-*-", "<p>-*-</p>\n"),
    ("--- x", "<p>--- x</p>\n"),
    ("+++", "<p>+++</p>\n"),
    ("===", "<p>===</p>\n"),
    ("- -", "<ul>\n<li>-</li>\n</ul>\n"),
    ("_ _ _", "<hr />\n"),
    ("a\n---\nb", "<p>a</p>\n<hr />\n<p>b</p>\n"),
    ("---\n---", "<hr />\n<hr />\n"),
];

#[test]
fn fenced_code() {
    check(FENCED_CODE);
}

const FENCED_CODE: &[(&str, &str)] = &[
    ("```\na\n```", "<pre><code>a</code></pre>\n"),
    (
        "```rust\nfn main() {}\n```\nafter",
        "<pre><code class=\"language-rust\">fn main() {}</code></pre>\n<p>after</p>\n",
    ),
    (
        "~~~\n  a\n\n  b\n~~~",
        "<pre><code>  a\n\n  b</code></pre>\n",
    ),
    (
        "```  js x  \na",
        "<pre><code class=\"language-js x\">a</code></pre>\n",
    ),
    ("```\n```", "<pre><code></code></pre>\n"),
    ("````\n```\n````", "<pre><code>```</code></pre>\n"),
    ("```\n````\nb", "<pre><code></code></pre>\n<p>b</p>\n"),
    ("~~~\n```\n~~~", "<pre><code>```</code></pre>\n"),
    ("```\n``` x\n```", "<pre><code>``` x</code></pre>\n"),
    ("```\n  ```  \nb", "<pre><code></code></pre>\n<p>b</p>\n"),
    (
        "```\n``\n~~~\n`` `\n```",
        "<pre><code>``\n~~~\n`` `</code></pre>\n",
    ),
    ("   ```\na\n   ```", "<pre><code>a</code></pre>\n"),
    ("    ```\na", "<pre><code>```</code></pre>\n<p>a</p>\n"),
    ("``\na\n``", "<p><code>\na\n</code></p>\n"),
    ("`~`\na", "<p><code>~</code>\na</p>\n"),
    ("~`~\na", "<p>~`~\na</p>\n"),
    (
        "```<\"'&>\n<b> & \"q\" 's'\n```",
        "<pre><code class=\"language-&lt;&quot;&#x27;&amp;&gt;\">&lt;b&gt; &amp; &quot;q&quot; &#x27;s&#x27;</code></pre>\n",
    ),
    (
        "```é🎉\né\n```",
        "<pre><code class=\"language-é🎉\">é</code></pre>\n",
    ),
    ("```\n\n\n```", "<pre><code>\n</code></pre>\n"),
];

#[test]
fn indented_code() {
    check(INDENTED_CODE);
}

const INDENTED_CODE: &[(&str, &str)] = &[
    ("    a\n    b", "<pre><code>a\nb</code></pre>\n"),
    ("\ta\n\t\tb", "<pre><code>a\n\tb</code></pre>\n"),
    ("      two", "<pre><code>  two</code></pre>\n"),
    (
        "    a\n\n    b\n\n\nc",
        "<pre><code>a\n\nb</code></pre>\n<p>c</p>\n",
    ),
    (
        "    a\n        \n    b",
        "<pre><code>a\n    \nb</code></pre>\n",
    ),
    ("    a\n   b", "<pre><code>a</code></pre>\n<p>   b</p>\n"),
    ("    a\n\n", "<pre><code>a</code></pre>\n"),
    (
        "    <b>&</b>",
        "<pre><code>&lt;b&gt;&amp;&lt;/b&gt;</code></pre>\n",
    ),
    ("para\n    not code", "<p>para\n    not code</p>\n"),
    ("    é🎉\n    - x", "<pre><code>é🎉\n- x</code></pre>\n"),
    ("    a\n      \n", "<pre><code>a\n  </code></pre>\n"),
];

#[test]
fn paragraphs() {
    check(PARAGRAPHS);
}

const PARAGRAPHS: &[(&str, &str)] = &[
    ("a\nb\n\nc", "<p>a\nb</p>\n<p>c</p>\n"),
    ("a\n# h", "<p>a</p>\n<h1>h</h1>\n"),
    ("a\n---", "<p>a</p>\n<hr />\n"),
    ("a\n```\nc\n```", "<p>a</p>\n<pre><code>c</code></pre>\n"),
    ("a\n~~~", "<p>a</p>\n<pre><code></code></pre>\n"),
    ("a\n<div>x</div>", "<p>a</p>\n<div>x</div>\n"),
    ("a\n  - b", "<p>a</p>\n<ul>\n<li>b</li>\n</ul>\n"),
    ("a\n####### x", "<p>a\n####### x</p>\n"),
    ("a\n#x", "<p>a\n#x</p>\n"),
    ("a\r\nb\r\n\r\nc", "<p>a\nb</p>\n<p>c</p>\n"),
    ("a\rb", "<p>a\rb</p>\n"),
    ("  lead and trail  ", "<p>  lead and trail  </p>\n"),
    ("a\n| b |", "<p>a\n| b |</p>\n"),
    ("\u{130} ß Σ", "<p>\u{130} ß Σ</p>\n"),
];
