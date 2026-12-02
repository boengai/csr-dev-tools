//! Quotes, lists, tables and raw HTML blocks, as whole HTML outputs.
//!
//! Every expected value is the output of the crate as it was before the split,
//! but for the `<style>` block, which the sanitizer strips since `main` rewrote it (#328).

use logic_markdown::markdown_to_html;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}

#[test]
fn blockquotes() {
    check(BLOCKQUOTES);
}

const BLOCKQUOTES: &[(&str, &str)] = &[
    ("> a", "<blockquote>\n<p>a</p>\n</blockquote>\n"),
    (">", "<blockquote>\n</blockquote>\n"),
    ("> a\n> b", "<blockquote>\n<p>a\nb</p>\n</blockquote>\n"),
    (
        ">\n> a\n>\n> b",
        "<blockquote>\n<p>a</p>\n<p>b</p>\n</blockquote>\n",
    ),
    (
        "> a\nlazy\n\nafter",
        "<blockquote>\n<p>a\nlazy</p>\n</blockquote>\n<p>after</p>\n",
    ),
    (
        "> > a",
        "<blockquote>\n<blockquote>\n<p>a</p>\n</blockquote>\n</blockquote>\n",
    ),
    (">> a", "<p>&gt;&gt; a</p>\n"),
    (">a", "<p>&gt;a</p>\n"),
    ("  > a", "<blockquote>\n<p>a</p>\n</blockquote>\n"),
    (
        "> - x\n> - y",
        "<blockquote>\n<ul>\n<li>x</li>\n<li>y</li>\n</ul>\n</blockquote>\n",
    ),
    (
        "> # h\n> ```\n> c\n> ```",
        "<blockquote>\n<h1>h</h1>\n<pre><code>c</code></pre>\n</blockquote>\n",
    ),
    (
        "> a\n  lazy indented",
        "<blockquote>\n<p>a\nlazy indented</p>\n</blockquote>\n",
    ),
    ("> a\n>b", "<blockquote>\n<p>a\n&gt;b</p>\n</blockquote>\n"),
    (">  two", "<blockquote>\n<p> two</p>\n</blockquote>\n"),
    (
        "para\n> quote",
        "<p>para</p>\n<blockquote>\n<p>quote</p>\n</blockquote>\n",
    ),
    ("para\n>\nmore", "<p>para\n&gt;\nmore</p>\n"),
    (
        "para\n  > quote",
        "<p>para</p>\n<blockquote>\n<p>quote</p>\n</blockquote>\n",
    ),
    (
        "> a\n\n> b",
        "<blockquote>\n<p>a</p>\n</blockquote>\n<blockquote>\n<p>b</p>\n</blockquote>\n",
    ),
    (">\t", "<p>&gt;\t</p>\n"),
];

#[test]
fn html_blocks() {
    check(HTML_BLOCKS);
}

const HTML_BLOCKS: &[(&str, &str)] = &[
    (
        "<div>\n<p>x</p>\n</div>\n\n**after**",
        "<div>\n<p>x</p>\n</div>\n<p><strong>after</strong></p>\n",
    ),
    (
        "<div>\n\n**after**",
        "<div>\n<p><strong>after</strong></p>\n",
    ),
    ("<div>\n   \nafter", "<div>\n<p>after</p>\n"),
    ("  <DIV class=\"a\">x</DIV>", "  <DIV class=\"a\">x</DIV>\n"),
    ("<pre>\n  keep\n</pre>", "<pre>\n  keep\n</pre>\n"),
    ("<style>a{}</style>", ""),
    (
        "<table><tr><td>1</td></tr></table>",
        "<table><tr><td>1</td></tr></table>\n",
    ),
    ("<img src=\"a.png\">", "<img src=\"a.png\">\n"),
    ("<img>", "<img>\n"),
    ("<img/>", "<img/>\n"),
    ("<imgx>", "<p>&lt;imgx&gt;</p>\n"),
    ("<img", "<p>&lt;img</p>\n"),
    ("<!-- c -->", "<!-- c -->\n"),
    (
        "<p>not a block</p>",
        "<p>&lt;p&gt;not a block&lt;/p&gt;</p>\n",
    ),
    ("<span>x</span>", "<p>&lt;span&gt;x&lt;/span&gt;</p>\n"),
    (
        "<div>\n# not a heading\n- not a list",
        "<div>\n# not a heading\n- not a list\n",
    ),
];

#[test]
fn tables() {
    check(TABLES);
}

const TABLES: &[(&str, &str)] = &[
    (
        "| a | b |\n| --- | --- |\n| 1 | 2 |",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    ),
    (
        "a|b\n-|-\n1|2",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    ),
    (
        "| a |\n|:--:|\n| 1 |\n\n| 2 |",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n<p>| 2 |</p>\n",
    ),
    (
        "| a |\n| --- |\n| 1 |\nno pipe",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n<p>no pipe</p>\n",
    ),
    (
        "| **a** | `b` |\n|---|---|",
        "<table>\n<thead>\n<tr>\n<th><strong>a</strong></th>\n<th><code>b</code></th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    (
        "| a | b |\n|---|---|\n| 1 |\n| 1 | 2 | 3 |\n||",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n<tr>\n<td>1</td>\n<td>2</td>\n<td>3</td>\n</tr>\n<tr>\n<td></td>\n</tr>\n</tbody>\n</table>\n",
    ),
    (
        "| a |\n| --- |\n   \n| 2 |",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n<p>| 2 |</p>\n",
    ),
    (
        "|a\n|-",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    (
        "x\n|-|",
        "<table>\n<thead>\n<tr>\n<th>x</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    (
        "- a\n|-|",
        "<table>\n<thead>\n<tr>\n<th>- a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    (
        "1. a\n|-|",
        "<table>\n<thead>\n<tr>\n<th>1. a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    ("| a |\n---\n| 1 |", "<p>| a |</p>\n<hr />\n<p>| 1 |</p>\n"),
    (
        "| a |\n|---||\n",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
    ("| a |\n| : |\n", "<p>| a |\n| : |</p>\n"),
    ("| a |\n| -a- |\n", "<p>| a |\n| -a- |</p>\n"),
    ("| a |\n| |\n", "<p>| a |\n| |</p>\n"),
    ("| a |\n|\n", "<p>| a |\n|</p>\n"),
    (
        "| a |\n| - : - |\n",
        "<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n</tbody>\n</table>\n",
    ),
];

#[test]
fn unordered_lists() {
    check(UNORDERED_LISTS);
}

const UNORDERED_LISTS: &[(&str, &str)] = &[
    ("- a\n- b", "<ul>\n<li>a</li>\n<li>b</li>\n</ul>\n"),
    (
        "* a\n+ b\n- c",
        "<ul>\n<li>a</li>\n<li>b</li>\n<li>c</li>\n</ul>\n",
    ),
    ("-a", "<p>-a</p>\n"),
    ("- ", "<ul>\n<li></li>\n</ul>\n"),
    ("- a\nb", "<ul>\n<li>a</li>\n</ul>\n<p>b</p>\n"),
    (
        "- a\n\n- b",
        "<ul>\n<li>a</li>\n</ul>\n<ul>\n<li>b</li>\n</ul>\n",
    ),
    (
        "  - a\n    - nested",
        "<ul>\n<li>a</li>\n<li>nested</li>\n</ul>\n",
    ),
    (
        "- **a** [b](c)",
        "<ul>\n<li><strong>a</strong> <a href=\"c\">b</a></li>\n</ul>\n",
    ),
    (
        "- [ ] todo\n- [x] done\n- [X] DONE",
        "<ul>\n<li><input type=\"checkbox\" disabled /> todo</li>\n<li><input type=\"checkbox\" disabled checked /> done</li>\n<li><input type=\"checkbox\" disabled checked /> DONE</li>\n</ul>\n",
    ),
    (
        "- [y] no\n- [x]no\n- [ ]\n- [x] ",
        "<ul>\n<li>[y] no</li>\n<li>[x]no</li>\n<li>[ ]</li>\n<li><input type=\"checkbox\" disabled checked /> </li>\n</ul>\n",
    ),
    ("- é\n- 🎉", "<ul>\n<li>é</li>\n<li>🎉</li>\n</ul>\n"),
    ("para\n- item", "<p>para</p>\n<ul>\n<li>item</li>\n</ul>\n"),
    ("para\n* item", "<p>para</p>\n<ul>\n<li>item</li>\n</ul>\n"),
    ("para\n+ item", "<p>para</p>\n<ul>\n<li>item</li>\n</ul>\n"),
];

#[test]
fn ordered_lists() {
    check(ORDERED_LISTS);
}

const ORDERED_LISTS: &[(&str, &str)] = &[
    ("1. a\n2. b", "<ol>\n<li>a</li>\n<li>b</li>\n</ol>\n"),
    (
        "5. a\n1. b",
        "<ol start=\"5\">\n<li>a</li>\n<li>b</li>\n</ol>\n",
    ),
    ("0. a", "<ol start=\"0\">\n<li>a</li>\n</ol>\n"),
    ("007. a", "<ol start=\"7\">\n<li>a</li>\n</ol>\n"),
    ("99999999999. a", "<ol>\n<li>a</li>\n</ol>\n"),
    (
        "1. a\n- b\n2. c",
        "<ol>\n<li>a</li>\n</ol>\n<ul>\n<li>b</li>\n</ul>\n<ol start=\"2\">\n<li>c</li>\n</ol>\n",
    ),
    ("1.a", "<p>1.a</p>\n"),
    (". a", "<p>. a</p>\n"),
    ("a. b", "<p>a. b</p>\n"),
    ("1a. b", "<p>1a. b</p>\n"),
    ("١. a", "<p>١. a</p>\n"),
    ("  3. a", "<ol start=\"3\">\n<li>a</li>\n</ol>\n"),
    (
        "1. [x] a\n2. [ ] b",
        "<ol>\n<li><input type=\"checkbox\" disabled checked /> a</li>\n<li><input type=\"checkbox\" disabled /> b</li>\n</ol>\n",
    ),
    (
        "1. a\n\n2. b",
        "<ol>\n<li>a</li>\n</ol>\n<ol start=\"2\">\n<li>b</li>\n</ol>\n",
    ),
    ("para\n1. item", "<p>para</p>\n<ol>\n<li>item</li>\n</ol>\n"),
    ("text. more", "<p>text. more</p>\n"),
];
