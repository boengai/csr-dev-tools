//! Lists, quotes and tables, as whole Markdown outputs.
//!
//! Every expected value is the output of the crate as it was before the split,
//! except the lists', which are as `main` writes them since #350: an item's
//! content is indented under its marker, so a list in it stays nested, and
//! only `li` elements are numbered.

use logic_markdown::html_to_markdown;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(html_to_markdown(input), *expected, "input: {input:?}");
    }
}

#[test]
fn lists() {
    check(LISTS);
}

const LISTS: &[(&str, &str)] = &[
    ("<ul><li>a</li><li>b</li></ul>", "- a\n- b\n"),
    ("<ol><li>a</li><li>b</li></ol>", "1. a\n2. b\n"),
    ("<ol>\n<li>a</li>\n<li>b</li>\n</ol>", "1. a\n2. b\n"),
    (
        "<ol><li>a</li><p>x</p><li>b</li></ol>",
        "1. a\n\nx\n\n2. b\n",
    ),
    ("<li>alone</li>", "- alone\n"),
    ("x<ul><li>a</li></ul>y", "x\n\n- a\ny\n"),
    ("x<ol><li>a</li></ol>y", "x\n\n1. a\ny\n"),
    (
        "<ol><li>a<ul><li>b</li></ul></li><li>c</li></ol>",
        "1. a\n   - b\n2. c\n",
    ),
    ("<ul><li>a<ol><li>b</li></ol></li></ul>", "- a\n  1. b\n"),
    ("<ol><ul><li>a</li></ul><li>b</li></ol>", "- a\n1. b\n"),
    ("<ol><div><li>a</li><li>b</li></div></ol>", "0. a\n0. b\n"),
    (
        "<ol><li><p>a</p></li><li><span><li>b</li></span></li></ol>",
        "1. a\n2. - b\n",
    ),
    ("<ul></ul>", ""),
    ("<li></li><li></li>", "-\n-\n"),
];

#[test]
fn task_lists() {
    check(TASK_LISTS);
}

const TASK_LISTS: &[(&str, &str)] = &[
    (
        "<ul><li><input type=\"checkbox\" checked> a</li><li><input type=\"checkbox\"> b</li></ul>",
        "- [x]  a\n- [ ]  b\n",
    ),
    ("<li><input type=\"text\" value=\"v\">a</li>", "- a\n"),
    ("<li><input checked>a</li>", "- a\n"),
    ("<li><span type=\"checkbox\">a</span></li>", "- a\n"),
    ("<li>a<input type=\"checkbox\"></li>", "- a[ ]\n"),
    (
        "<input type=\"checkbox\" checked><input type=\"checkbox\">",
        "[x][ ]\n",
    ),
    ("<input type=\"radio\" checked>", ""),
    ("<input checked>", ""),
    ("<input type=\"text\" type=\"checkbox\">", ""),
    (
        "<li><input type=\"text\" type=\"checkbox\">a</li>",
        "- [ ] a\n",
    ),
    (
        "<div><input type=\"checkbox\" checked=\"\">x</div>",
        "[x]x\n",
    ),
];

#[test]
fn blockquotes() {
    check(BLOCKQUOTES);
}

const BLOCKQUOTES: &[(&str, &str)] = &[
    ("<blockquote>a</blockquote>", "> a\n"),
    (
        "x<blockquote><p>a</p><p>b</p></blockquote>y",
        "x\n\n> a\n>\n> b\ny\n",
    ),
    (
        "<blockquote><blockquote>a</blockquote></blockquote>",
        "> > a\n",
    ),
    ("<blockquote>  </blockquote>", ""),
    ("<blockquote>a<br>b</blockquote>", "> a\n> b\n"),
    ("<ol><li><blockquote>q</blockquote></li></ol>", "1. > q\n"),
    (
        "<pre><blockquote>a  b</blockquote></pre>",
        "```\n\n> a  b\n```\n",
    ),
];

#[test]
fn tables() {
    check(TABLES);
}

const TABLES: &[(&str, &str)] = &[
    (
        "<table><thead><tr><th>a</th><th>b</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>",
        "| a | b |\n| --- | --- |\n| 1 | 2 |\n",
    ),
    (
        "x<table><tr><td>a</td></tr><tr><td>1</td></tr></table>y",
        "x\n\n| a |\n| --- |\n| 1 |\ny\n",
    ),
    (
        "<table><tbody><tr><td>a</td></tr><tr><td>1</td></tr></tbody></table>",
        "| a |\n| --- |\n| 1 |\n",
    ),
    ("<table></table>", ""),
    ("x<table></table>y", "x\n\ny\n"),
    ("<table><thead></thead><tbody></tbody></table>", ""),
    ("<table><tr></tr></table>", ""),
    (
        "<table><tbody><tr></tr><tr><td>b</td></tr></tbody></table>",
        "|\n|\n| b |\n",
    ),
    (
        "<table><thead><tr><th>a</th></tr><tr><th>dropped</th></tr></thead></table>",
        "| a |\n| --- |\n",
    ),
    (
        "<table><thead><tr></tr><tr><th>a</th></tr></thead></table>",
        "| a |\n| --- |\n",
    ),
    (
        "<table><tr></tr><tr><td>a</td></tr></table>",
        "| a |\n| --- |\n",
    ),
    (
        "<table><tfoot><tr><td>f</td></tr></tfoot><tbody><tr><td>b</td></tr></tbody><tr><td>h</td></tr></table>",
        "| h |\n| --- |\n| f |\n| b |\n",
    ),
    (
        "<table><tr><td>h</td></tr><tfoot><tr><td>f</td></tr></tfoot></table>",
        "| h |\n| --- |\n| f |\n",
    ),
    (
        "<table><thead><th>x</th><tr><td>h</td></tr></thead><tbody><td>y</td><tr><td> <b>1</b> </td><p>z</p></tr></tbody><tfoot><td>w</td></tfoot><caption>c</caption><td>loose</td></table>",
        "| h |\n| --- |\n| **1** |\n",
    ),
    (
        "<table><tr><th>a</th></tr><tr><td>1</td><td>2</td></tr><tr></tr></table>",
        "| a |\n| --- |\n| 1 | 2 |\n|\n",
    ),
    (
        "<table><colgroup><tr><td>no</td></tr></colgroup></table>",
        "",
    ),
    (
        "<ol><li><table><tr><td><li>c</li></td></tr></table></li></ol>",
        "1. | - c |\n   | --- |\n",
    ),
    ("<thead><tr><th>a</th><td>b</td></tr></thead>", "ab\n"),
    (
        "<tbody>a</tbody><tfoot>b</tfoot><tr>c</tr><th>d</th><td>e</td>",
        "abcde\n",
    ),
];
