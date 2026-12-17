//! Markdown inside a line, as whole HTML outputs.
//!
//! Every expected value is the output of the crate as it was before the split,
//! but for the `vbscript:` link target, which the sanitizer neuters since `main` rewrote it (#328).

use logic_markdown::markdown_to_html;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}

#[test]
fn text_is_escaped() {
    check(TEXT_IS_ESCAPED);
}

const TEXT_IS_ESCAPED: &[(&str, &str)] = &[
    (
        "a & b < c > d \" e ' f",
        "<p>a &amp; b &lt; c &gt; d &quot; e &#x27; f</p>\n",
    ),
    ("&amp; &lt;", "<p>&amp;amp; &amp;lt;</p>\n"),
];

#[test]
fn code_spans() {
    check(CODE_SPANS);
}

const CODE_SPANS: &[(&str, &str)] = &[
    ("`a`", "<p><code>a</code></p>\n"),
    ("``a`b``", "<p><code>a`b</code></p>\n"),
    ("` a `", "<p><code>a</code></p>\n"),
    ("`  a  `", "<p><code> a </code></p>\n"),
    ("`  `", "<p><code></code></p>\n"),
    ("` `", "<p><code> </code></p>\n"),
    ("` a`", "<p><code> a</code></p>\n"),
    ("`a `", "<p><code>a </code></p>\n"),
    ("`a", "<p>`a</p>\n"),
    ("a`", "<p>a`</p>\n"),
    ("``a`", "<p>`<code>a</code></p>\n"),
    ("`a``", "<p>`a``</p>\n"),
    ("`a``b`", "<p><code>a``b</code></p>\n"),
    ("`` ` ``", "<p><code>`</code></p>\n"),
    (
        "`<b> & **x**`",
        "<p><code>&lt;b&gt; &amp; **x**</code></p>\n",
    ),
    ("x`a`y`b`z", "<p>x<code>a</code>y<code>b</code>z</p>\n"),
    (
        "``` a ``` b",
        "<pre><code class=\"language-a ``` b\"></code></pre>\n",
    ),
    ("a `b\nc` d", "<p>a <code>b\nc</code> d</p>\n"),
    ("`é🎉`", "<p><code>é🎉</code></p>\n"),
];

#[test]
fn strong_and_emphasis() {
    check(STRONG_AND_EMPHASIS);
}

const STRONG_AND_EMPHASIS: &[(&str, &str)] = &[
    ("**a**", "<p><strong>a</strong></p>\n"),
    ("__a__", "<p><strong>a</strong></p>\n"),
    ("*a*", "<p><em>a</em></p>\n"),
    ("_a_", "<p><em>a</em></p>\n"),
    ("***a***", "<p><strong>*a</strong>*</p>\n"),
    ("___a___", "<p><strong>_a</strong>_</p>\n"),
    ("**a *b* c**", "<p><strong>a <em>b</em> c</strong></p>\n"),
    ("*a **b** c*", "<p><em>a </em><em>b</em><em> c</em></p>\n"),
    ("**a", "<p>**a</p>\n"),
    ("a**", "<p>a**</p>\n"),
    ("*a", "<p>*a</p>\n"),
    ("__a_", "<p><em>_a</em></p>\n"),
    ("_a__", "<p><em>a</em>_</p>\n"),
    ("**a*", "<p><em>*a</em></p>\n"),
    ("**", "<p>**</p>\n"),
    ("****", "<hr />\n"),
    ("*****", "<hr />\n"),
    ("__", "<p>__</p>\n"),
    ("____", "<hr />\n"),
    ("* *", "<ul>\n<li>*</li>\n</ul>\n"),
    ("a_b_c", "<p>a<em>b</em>c</p>\n"),
    (
        "**é** __🎉__",
        "<p><strong>é</strong> <strong>🎉</strong></p>\n",
    ),
    ("a * b", "<p>a * b</p>\n"),
    (
        "**a**b**c**",
        "<p><strong>a</strong>b<strong>c</strong></p>\n",
    ),
    ("*`*`*", "<p><em>`</em>`*</p>\n"),
];

#[test]
fn strikethrough() {
    check(STRIKETHROUGH);
}

const STRIKETHROUGH: &[(&str, &str)] = &[
    ("~~a~~", "<p><del>a</del></p>\n"),
    ("~~**a**~~", "<p><del><strong>a</strong></del></p>\n"),
    ("~~a", "<p>~~a</p>\n"),
    ("~a~", "<p>~a~</p>\n"),
    ("~~", "<p>~~</p>\n"),
    ("~~~~", "<pre><code></code></pre>\n"),
    ("~~~~~", "<pre><code></code></pre>\n"),
    ("a~~b~~c", "<p>a<del>b</del>c</p>\n"),
    ("~~a~b~~", "<p><del>a~b</del></p>\n"),
];

#[test]
fn links() {
    check(LINKS);
}

const LINKS: &[(&str, &str)] = &[
    ("[t](u)", "<p><a href=\"u\">t</a></p>\n"),
    (
        "[**b** `c`](u)",
        "<p><a href=\"u\"><strong>b</strong> <code>c</code></a></p>\n",
    ),
    ("[a [b] c](u)", "<p><a href=\"u\">a [b] c</a></p>\n"),
    ("[a](f(x))", "<p><a href=\"f(x)\">a</a></p>\n"),
    ("[a](f(x)", "<p>[a](f(x)</p>\n"),
    ("[a](b", "<p>[a](b</p>\n"),
    ("[a]", "<p>[a]</p>\n"),
    ("[a] (b)", "<p>[a] (b)</p>\n"),
    ("[a]b", "<p>[a]b</p>\n"),
    ("[a", "<p>[a</p>\n"),
    ("[", "<p>[</p>\n"),
    ("[](u)", "<p><a href=\"u\"></a></p>\n"),
    ("[a]()", "<p><a href=\"\">a</a></p>\n"),
    ("[[a](b)", "<p>[<a href=\"b\">a</a></p>\n"),
    ("[a]](b)", "<p>[a]](b)</p>\n"),
    ("[a](u \"t\")", "<p><a href=\"u &quot;t&quot;\">a</a></p>\n"),
    (
        "[\"'<&](\"'<&)",
        "<p><a href=\"&quot;&#x27;&lt;&amp;\">&quot;&#x27;&lt;&amp;</a></p>\n",
    ),
    (
        "x [a](b) y [c](d) z",
        "<p>x <a href=\"b\">a</a> y <a href=\"d\">c</a> z</p>\n",
    ),
    ("[é](🎉)", "<p><a href=\"🎉\">é</a></p>\n"),
];

#[test]
fn images() {
    check(IMAGES);
}

const IMAGES: &[(&str, &str)] = &[
    ("![a](b.png)", "<p><img src=\"b.png\" alt=\"a\" /></p>\n"),
    (
        "![**a** `c`](b)",
        "<p><img src=\"b\" alt=\"**a** `c`\" /></p>\n",
    ),
    ("![[x]](y)", "<p><img src=\"y\" alt=\"[x]\" /></p>\n"),
    ("![a](f(x))", "<p><img src=\"f(x)\" alt=\"a\" /></p>\n"),
    ("![a](b", "<p>![a](b</p>\n"),
    ("![a]", "<p>![a]</p>\n"),
    ("!a", "<p>!a</p>\n"),
    ("!", "<p>!</p>\n"),
    ("![", "<p>![</p>\n"),
    ("!!", "<p>!!</p>\n"),
    ("![](x)", "<p><img src=\"x\" alt=\"\" /></p>\n"),
    (
        "![\"<&'](\"<&')",
        "<p><img src=\"&quot;&lt;&amp;&#x27;\" alt=\"&quot;&lt;&amp;&#x27;\" /></p>\n",
    ),
    ("x ![a](b) y", "<p>x <img src=\"b\" alt=\"a\" /> y</p>\n"),
];

#[test]
fn unsafe_link_targets_become_a_hash() {
    check(UNSAFE_LINK_TARGETS_BECOME_A_HASH);
}

const UNSAFE_LINK_TARGETS_BECOME_A_HASH: &[(&str, &str)] = &[
    ("[a](javascript:alert(1))", "<p><a href=\"#\">a</a></p>\n"),
    ("[a](JaVaScRiPt:x)", "<p><a href=\"#\">a</a></p>\n"),
    ("[a](  javascript:x  )", "<p><a href=\"#\">a</a></p>\n"),
    ("[a](DATA:text/html,x)", "<p><a href=\"#\">a</a></p>\n"),
    (
        "![a](data:image/png;base64,x)",
        "<p><img src=\"#\" alt=\"a\" /></p>\n",
    ),
    ("![a](javascript:x)", "<p><img src=\"#\" alt=\"a\" /></p>\n"),
    ("[a](vbscript:x)", "<p><a href=\"#\">a</a></p>\n"),
    (
        "[a]( https://a.b )",
        "<p><a href=\" https://a.b \">a</a></p>\n",
    ),
    (
        "[a](xjavascript:x)",
        "<p><a href=\"xjavascript:x\">a</a></p>\n",
    ),
    (
        "<javascript://x>",
        "<p><a href=\"#\">javascript://x</a></p>\n",
    ),
    ("<data:a@b>", "<p><a href=\"#\">data:a@b</a></p>\n"),
];

#[test]
fn autolinks() {
    check(AUTOLINKS);
}

const AUTOLINKS: &[(&str, &str)] = &[
    (
        "<http://a.b>",
        "<p><a href=\"http://a.b\">http://a.b</a></p>\n",
    ),
    ("<a@b.c>", "<p><a href=\"a@b.c\">a@b.c</a></p>\n"),
    (
        "x <https://a.b/?q=1&r=2> y",
        "<p>x <a href=\"https://a.b/?q=1&amp;r=2\">https://a.b/?q=1&amp;r=2</a> y</p>\n",
    ),
    ("<abc>", "<p>&lt;abc&gt;</p>\n"),
    ("<a b://c>", "<p>&lt;a b://c&gt;</p>\n"),
    ("<http://a\nb>", "<p>&lt;http://a\nb&gt;</p>\n"),
    ("<http://x", "<p>&lt;http://x</p>\n"),
    ("<", "<p>&lt;</p>\n"),
    ("<>", "<p>&lt;&gt;</p>\n"),
    ("a < b > c", "<p>a &lt; b &gt; c</p>\n"),
    (
        "<http://**a**>",
        "<p><a href=\"http://**a**\">http://<strong>a</strong></a></p>\n",
    ),
    (
        "<http://a_b_c>",
        "<p><a href=\"http://a_b_c\">http://a<em>b</em>c</a></p>\n",
    ),
    ("<é@🎉>", "<p><a href=\"é@🎉\">é@🎉</a></p>\n"),
];

#[test]
fn hard_line_breaks() {
    check(HARD_LINE_BREAKS);
}

const HARD_LINE_BREAKS: &[(&str, &str)] = &[
    ("a\\\nb", "<p>a<br />\nb</p>\n"),
    ("a  \nb", "<p>a<br />\nb</p>\n"),
    ("a     \nb", "<p>a<br />\nb</p>\n"),
    ("a \nb", "<p>a \nb</p>\n"),
    ("a  b", "<p>a  b</p>\n"),
    ("a  ", "<p>a  </p>\n"),
    ("a\\", "<p>a\\</p>\n"),
    ("a\\x", "<p>a\\x</p>\n"),
    ("a\\ \nb", "<p>a\\ \nb</p>\n"),
    ("a  c\nb", "<p>a  c\nb</p>\n"),
    ("a   x", "<p>a   x</p>\n"),
    ("  \nb", "<p>b</p>\n"),
    (
        "`a`  \n**b**\\\nc",
        "<p><code>a</code><br />\n<strong>b</strong><br />\nc</p>\n",
    ),
    ("a\t\t\nb", "<p>a\t\t\nb</p>\n"),
];

#[test]
fn priority() {
    check(PRIORITY);
}

const PRIORITY: &[(&str, &str)] = &[
    ("`**a**`", "<p><code>**a**</code></p>\n"),
    ("**`a`**", "<p><strong><code>a</code></strong></p>\n"),
    (
        "![a](b)[c](d)<e@f>~~g~~",
        "<p><img src=\"b\" alt=\"a\" /><a href=\"d\">c</a><a href=\"e@f\">e@f</a><del>g</del></p>\n",
    ),
    ("[a`](b)`", "<p><a href=\"b\">a`</a>`</p>\n"),
    ("*a_b*c_", "<p><em>a_b</em>c_</p>\n"),
    ("<a@b>*c*", "<p><a href=\"a@b\">a@b</a><em>c</em></p>\n"),
    ("~~*a~~*", "<p><del>*a</del>*</p>\n"),
];
