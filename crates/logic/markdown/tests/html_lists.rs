//! Lists in HTML, written as Markdown that keeps them nested (#350).
//!
//! These are `main`'s tests of the `markdown` wasm package's list rendering
//! (its #1029), run against `logic-markdown`: both must write the same
//! Markdown, because the PDF is typeset from it.

use logic_markdown::html_to_markdown;

#[test]
fn a_nested_list_stays_nested() {
    // It used to come out flat: `- parent\n\n- child`.
    assert_eq!(
        html_to_markdown("<ul><li>parent<ul><li>child</li></ul></li></ul>"),
        "- parent\n  - child\n"
    );
    assert_eq!(
        html_to_markdown("<ol><li>parent<ol><li>child</li></ol></li><li>next</li></ol>"),
        "1. parent\n   1. child\n2. next\n"
    );
}

#[test]
fn lists_of_both_kinds_nest_in_each_other() {
    assert_eq!(
        html_to_markdown("<ol><li>a<ul><li>b<ol><li>c</li></ol></li></ul></li><li>d</li></ol>"),
        "1. a\n   - b\n     1. c\n2. d\n"
    );
    assert_eq!(
        html_to_markdown("<ul><li>a<ol><li>b</li><li>c</li></ol></li><li>d</li></ul>"),
        "- a\n  1. b\n  2. c\n- d\n"
    );
}

#[test]
fn a_sublist_in_an_item_that_starts_with_it_nests() {
    assert_eq!(
        html_to_markdown("<ul><li><ul><li>x</li></ul></li></ul>"),
        "- - x\n"
    );
}

#[test]
fn an_item_is_indented_past_a_two_digit_number() {
    let items: String = (1..=10)
        .map(|i| {
            if i == 10 {
                "<li>ten<ul><li>sub</li></ul></li>".to_string()
            } else {
                format!("<li>{i}</li>")
            }
        })
        .collect();
    let md = html_to_markdown(&format!("<ol>{items}</ol>"));
    assert!(md.contains("\n10. ten\n    - sub\n"), "got: {md:?}");
}

#[test]
fn whitespace_between_list_tags_is_not_an_item() {
    // A pretty-printed list counted its blanks as items (`2.`, `4.`) and put a
    // space before each marker.
    assert_eq!(
        html_to_markdown("<ol>\n<li>a</li>\n<li>b</li>\n</ol>"),
        "1. a\n2. b\n"
    );
    assert_eq!(
        html_to_markdown(
            "<ul>\n  <li>a\n    <ul>\n      <li>b</li>\n    </ul>\n  </li>\n  <li>c</li>\n</ul>"
        ),
        "- a\n  - b\n- c\n"
    );
}

#[test]
fn blocks_in_an_item_stay_in_the_item() {
    let cases = [
        ("<ul><li><p>a</p></li><li><p>b</p></li></ul>", "- a\n- b\n"),
        (
            "<ul><li><p>a</p><p>b</p></li><li>c</li></ul>",
            "- a\n\n  b\n- c\n",
        ),
        (
            "<ul><li>a<pre><code>x\n\ny</code></pre></li></ul>",
            "- a\n\n  ```\n  x\n\n  y\n  ```\n",
        ),
        (
            "<ul><li>a<blockquote>q</blockquote></li></ul>",
            "- a\n\n  > q\n",
        ),
        ("<ul><li>a<br>b</li></ul>", "- a\n  b\n"),
        // Pretty-printed: the blanks before the first block are not a line.
        (
            "<ul>\n<li>\n  <p>a</p>\n  <p>b</p>\n</li>\n</ul>",
            "- a\n\n  b\n",
        ),
        (
            "<ol>\n<li>\n  <pre><code>x</code></pre>\n</li>\n</ol>",
            "1. ```\n   x\n   ```\n",
        ),
        (
            "<ul><li>\n<ul>\n<li>\n<p>a</p>\n</li>\n</ul>\n</li></ul>",
            "- - a\n",
        ),
        (
            "<ul><li><input type=\"checkbox\" checked> done</li></ul>",
            "- [x]  done\n",
        ),
    ];
    for (html, markdown) in cases {
        assert_eq!(html_to_markdown(html), markdown, "input: {html:?}");
    }
}

#[test]
fn text_after_a_sublist_or_a_quote_is_not_part_of_it() {
    // Without the blank line the text runs on from the last line of the
    // sublist or the quote.
    assert_eq!(
        html_to_markdown("<ul><li>a<ul><li>b</li></ul>tail</li><li>c</li></ul>"),
        "- a\n  - b\n\n  tail\n- c\n"
    );
    assert_eq!(
        html_to_markdown("<ul><li><blockquote>q</blockquote>tail</li></ul>"),
        "- > q\n\n  tail\n"
    );
    // Nothing follows: no blank line.
    assert_eq!(
        html_to_markdown("<ul><li>a<ul><li>b</li></ul> </li><li>c</li></ul>"),
        "- a\n  - b\n- c\n"
    );
}

#[test]
fn text_that_reads_as_a_link_definition_is_escaped() {
    // A definition shows nothing, so the text would be lost.
    let cases = [
        (
            "<ul><li><blockquote>q</blockquote>[Status]: pending</li></ul>",
            "- > q\n\n  \\[Status]: pending\n",
        ),
        (
            "<ul><li>a<ul><li>b</li></ul> [Status]: pending</li></ul>",
            "- a\n  - b\n\n   \\[Status]: pending\n",
        ),
        ("<p>[1]: x</p>", "\\[1]: x\n"),
        // The label may end in a later element.
        ("<p>[<b>Status</b>]: x</p>", "\\[**Status**]: x\n"),
        ("<p><span>[Status]</span>: x</p>", "\\[Status]: x\n"),
        // In a link's label the escape would leave `]` to end the label.
        (
            "<a href=\"u\">Status<br>[UTC]: noon</a>",
            "[Status\n[UTC]: noon](u)\n",
        ),
        // Not at the start of a block, or not a definition.
        (
            "<p>see [1]: x</p><p>[note] x</p>",
            "see [1]: x\n\n[note] x\n",
        ),
        ("<p><a href=\"u\">t</a>: x</p>", "[t](u): x\n"),
        ("<pre>[1]: x</pre>", "```\n[1]: x\n```\n"),
    ];
    for (html, markdown) in cases {
        assert_eq!(html_to_markdown(html), markdown, "input: {html:?}");
    }
    // A paragraph in a link is a block of its own.
    assert!(
        html_to_markdown("<a href=\"u\"><p>[Status]: x</p><p>y</p></a>")
            .contains("\n\\[Status]: x\n")
    );
}
