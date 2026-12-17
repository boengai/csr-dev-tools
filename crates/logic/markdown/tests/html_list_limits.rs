//! The limits of list rendering in HTML to Markdown (#350): the nesting cap,
//! a list that starts with an empty item, a rule that starts an item.
//!
//! `main`'s tests of the `markdown` wasm package (its #1029), run against
//! `logic-markdown`: both must write the same Markdown, because the PDF is
//! typeset from it.

use logic_markdown::html_to_markdown;

/// The depth past which a list adds no marker and no indent.
const MAX_LIST_DEPTH: usize = 16;

#[test]
fn many_blank_spans_are_read_in_linear_time() {
    // Not timed (`Instant::now` is disallowed: it panics on wasm32): a scan
    // that went quadratic would not come back.
    let html = format!("<p>{}</p>", "<span> </span>".repeat(200_000));
    assert_eq!(html_to_markdown(&html), "");
}

#[test]
fn an_item_after_a_quote_past_the_cap_is_not_part_of_the_quote() {
    let html = format!(
        "{}<blockquote>q</blockquote></li><li>next{}",
        "<ul><li>".repeat(MAX_LIST_DEPTH + 1),
        "</li></ul>".repeat(MAX_LIST_DEPTH + 1)
    );
    let md = html_to_markdown(&html);
    let lines: Vec<&str> = md.lines().map(str::trim).collect();
    assert!(
        lines[0].ends_with("> q") && lines[1].is_empty() && lines[2] == "next",
        "got {md:?}"
    );
}

#[test]
fn a_sublist_that_starts_with_an_empty_item_is_not_a_heading() {
    // `a` with `-` under it is a heading, and an empty item cannot follow a
    // paragraph without a blank line.
    let cases = [
        (
            "<ul><li>a<ul><li></li><li>b</li></ul></li></ul>",
            "- a\n\n  -\n  - b\n",
        ),
        (
            "<ul><li>a<ol><li> </li><li>b</li></ol></li></ul>",
            "- a\n\n  1.\n  2. b\n",
        ),
        ("<ul><li><ul><li></li></ul></li></ul>", "- -\n"),
    ];
    for (html, markdown) in cases {
        assert_eq!(html_to_markdown(html), markdown, "input: {html:?}");
    }
}

#[test]
fn three_markers_on_one_line_are_not_a_divider() {
    // `- - -` is a divider, so the outer item's content starts below it.
    let cases = [
        (
            "<ul><li><ul><li><ul><li></li><li>x</li></ul></li></ul></li></ul>",
            "-\n  - -\n    - x\n",
        ),
        (
            "<ul><li><ul><li><ul><li><ul><li></li></ul></li></ul></li></ul></li></ul>",
            "- -\n    - -\n",
        ),
        (
            "<ul><li><ul><li><ul><li>x</li></ul></li></ul></li></ul>",
            "- - - x\n",
        ),
    ];
    for (html, markdown) in cases {
        assert_eq!(html_to_markdown(html), markdown, "input: {html:?}");
    }
}

#[test]
fn a_rule_that_starts_an_item_stays_in_it() {
    // `- ---` is one divider across the page, not an item.
    assert_eq!(
        html_to_markdown("<ul><li>\n<hr>a</li></ul>"),
        "- ***\n  a\n"
    );
    assert_eq!(html_to_markdown("<ol><li><hr></li></ol>"), "1. ***\n");
}

#[test]
fn a_list_in_a_quote_or_a_table_cell_is_as_before() {
    assert_eq!(
        html_to_markdown("<blockquote><ul><li>a<ul><li>b</li></ul></li></ul></blockquote>"),
        "> - a\n>   - b\n"
    );
    assert_eq!(
        html_to_markdown("<table><tr><td><ul><li>a</li></ul></td></tr></table>"),
        "| - a |\n| --- |\n"
    );
}

#[test]
fn lists_nested_past_the_cap_keep_their_text_and_stop_indenting() {
    let depth = MAX_LIST_DEPTH + 10;
    let html = format!(
        "{}x{}",
        "<ul><li>a".repeat(depth),
        "</li></ul>".repeat(depth)
    );
    let md = html_to_markdown(&html);
    // One marker for each level up to the cap, then the text of the rest.
    assert_eq!(md.matches("- ").count(), MAX_LIST_DEPTH, "got: {md:?}");
    assert_eq!(md.matches('a').count(), depth, "got: {md:?}");
    assert!(md.contains('x'));
    let widest = md
        .lines()
        .map(|l| l.len() - l.trim_start().len())
        .max()
        .unwrap();
    assert_eq!(widest, 2 * MAX_LIST_DEPTH, "got: {md:?}");
}

#[test]
fn the_deepest_tree_the_parser_keeps_converts_in_a_small_stack() {
    // The parser keeps 256 open elements, and an item is written apart from
    // the list around it, so each level holds a piece of the output. Run in
    // 1 MiB, the stack a wasm module has, with debug frames, the largest.
    let html = "<ul><li>a<ol><li>b<blockquote>".repeat(100) + "x";
    let converted = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || html_to_markdown(&html))
        .unwrap()
        .join()
        .unwrap();
    assert!(converted.contains('x'));
    assert_eq!(converted.matches("- ").count(), MAX_LIST_DEPTH / 2);
}

#[test]
fn the_cap_is_on_the_seventeenth_list_and_no_earlier() {
    // The lists up to the cap each add a marker; the one past it adds none,
    // and its text stays.
    for (depth, markers) in [
        (MAX_LIST_DEPTH - 1, MAX_LIST_DEPTH - 1),
        (MAX_LIST_DEPTH, MAX_LIST_DEPTH),
        (MAX_LIST_DEPTH + 1, MAX_LIST_DEPTH),
        (MAX_LIST_DEPTH + 2, MAX_LIST_DEPTH),
    ] {
        let html = format!(
            "{}x{}",
            "<ul><li>a".repeat(depth),
            "</li></ul>".repeat(depth)
        );
        let md = html_to_markdown(&html);
        assert_eq!(md.matches("- ").count(), markers, "{depth}: {md:?}");
        assert_eq!(md.matches('a').count(), depth, "{depth}: {md:?}");
    }
}

#[test]
fn only_a_rule_alone_on_a_line_is_written_as_one_that_stays_in_the_item() {
    let cases = [
        ("<ul><li>---a</li></ul>", "- ---a\n"),
        ("<ul><li>--- b</li></ul>", "- --- b\n"),
        ("<ul><li>---</li></ul>", "- ***\n"),
        ("<ul><li>---<p>b</p></li></ul>", "- ***\n\n  b\n"),
        ("<ol><li>---a</li></ol>", "1. ---a\n"),
    ];
    for (html, markdown) in cases {
        assert_eq!(html_to_markdown(html), markdown, "input: {html:?}");
    }
}
