//! How deep Markdown and HTML may nest. Past the limits the elements stay as
//! deep as the limit and the rest is text, so that reading and rendering them
//! cannot use up the call stack (`main`'s wasm package traps there, at a few
//! thousand levels, and stays broken). Each limit is 256 levels.

use logic_markdown::{html_to_markdown, markdown_to_html};

const LIMIT: usize = 256;

#[test]
fn nested_quotes_in_html_are_read_to_the_limit_and_no_deeper() {
    let nested = |levels: usize| {
        let html = format!(
            "{}x{}",
            "<blockquote>".repeat(levels),
            "</blockquote>".repeat(levels)
        );
        html_to_markdown(&html)
    };
    let at_limit = nested(LIMIT);
    assert_eq!(at_limit, format!("{}x\n", "> ".repeat(LIMIT)));
    assert_ne!(at_limit, nested(LIMIT - 1));
    // The levels past the limit have no content: the text stays in the last one.
    assert_eq!(nested(LIMIT + 1), at_limit);
    assert_eq!(nested(LIMIT + 5000), at_limit);
}

#[test]
fn an_element_past_the_limit_is_left_out_and_its_content_goes_to_the_one_that_is_open() {
    let html = format!("{}a<b>c</b>d", "<blockquote>".repeat(LIMIT));
    assert_eq!(
        html_to_markdown(&html),
        format!("{}acd\n", "> ".repeat(LIMIT))
    );
    let deeper = format!(
        "{}a<blockquote>q</blockquote>b",
        "<blockquote>".repeat(LIMIT)
    );
    assert_eq!(
        html_to_markdown(&deeper),
        format!("{}aqb\n", "> ".repeat(LIMIT))
    );
}

#[test]
fn html_nested_far_past_the_limit_converts_without_the_call_stack() {
    for levels in [1_000, 50_000] {
        for open in [
            "<div>",
            "<ul><li>",
            "<ol><li>",
            "<blockquote>",
            "<b>",
            "<a href=x>",
            "<pre><code>",
            "<h1>",
            "<p>",
        ] {
            let html = format!("{}x", open.repeat(levels));
            assert!(html_to_markdown(&html).contains('x'), "{open} x {levels}");
        }
    }
}

#[test]
fn a_deep_document_is_dropped_without_the_call_stack_too() {
    let html = format!(
        "{}x{}",
        "<div>".repeat(1_000_000),
        "</div>".repeat(1_000_000)
    );
    assert_eq!(html_to_markdown(&html), "x\n");
}

#[test]
fn nested_quotes_in_markdown_are_read_to_the_limit_and_no_deeper() {
    let nested = |levels: usize| markdown_to_html(&format!("{}x", "> ".repeat(levels)));
    let at_limit = nested(LIMIT);
    assert_eq!(at_limit.matches("<blockquote>").count(), LIMIT);
    assert_eq!(at_limit.matches("</blockquote>").count(), LIMIT);
    assert!(at_limit.contains("<p>x</p>"));
    assert_eq!(nested(LIMIT - 1).matches("<blockquote>").count(), LIMIT - 1);
    // A quote past the limit is the text of a paragraph.
    let past = nested(LIMIT + 3);
    assert_eq!(past.matches("<blockquote>").count(), LIMIT);
    assert!(past.contains("<p>&gt; &gt; &gt; x</p>"), "{past}");
}

#[test]
fn markdown_nested_far_past_the_limit_converts_without_the_call_stack() {
    for levels in [1_000, 100_000] {
        let html = markdown_to_html(&format!("{}x", "> ".repeat(levels)));
        assert_eq!(html.matches("<blockquote>").count(), LIMIT);
        assert!(html.contains('x'));
    }
}

/// `[` ... `](u)`, `levels` links deep: a link's text may hold a link.
fn nested_links(levels: usize) -> String {
    format!("{}x{}", "[".repeat(levels), "](u)".repeat(levels))
}

#[test]
fn nested_links_are_read_to_the_limit_and_no_deeper() {
    for (levels, links) in [
        (LIMIT - 1, LIMIT - 1),
        (LIMIT, LIMIT),
        (LIMIT + 1, LIMIT),
        (2000, LIMIT),
    ] {
        let html = markdown_to_html(&nested_links(levels));
        assert_eq!(html.matches("<a href=\"u\">").count(), links, "{levels}");
    }
    // The text that is not a link past the limit is as it was written.
    let html = markdown_to_html(&nested_links(LIMIT + 2));
    assert!(html.contains("[x](u)](u)"), "{html}");
}

#[test]
fn marks_nested_far_past_the_limit_convert_without_the_call_stack() {
    for levels in [1_000, 10_000] {
        for input in [
            nested_links(levels),
            format!("{}x{}", "[*".repeat(levels), "*](u)".repeat(levels)),
            format!("{}x{}", "[`a` _".repeat(levels), "_](u)".repeat(levels)),
        ] {
            assert!(markdown_to_html(&input).contains('x'));
        }
    }
}

#[test]
fn a_mark_around_the_links_takes_one_of_their_levels() {
    // The `*` is one level, so the links under it are the limit less one.
    let html = markdown_to_html(&format!("*{}*", nested_links(LIMIT + 10)));
    assert_eq!(html.matches("<a href=\"u\">").count(), LIMIT - 1);
    assert!(html.starts_with("<p><em><a href=\"u\">"), "{html}");
    let html = markdown_to_html(&format!("~~*{}*~~", nested_links(LIMIT + 10)));
    assert_eq!(html.matches("<a href=\"u\">").count(), LIMIT - 2);
}

#[test]
fn the_closing_tag_of_an_element_left_out_does_not_end_one_that_is_open() {
    let html = format!("{}<b>x</b></blockquote>after", "<blockquote>".repeat(LIMIT));
    let markdown = html_to_markdown(&html);
    // `b` is left out, and so is its `</b>`: the `</blockquote>` ends the last quote.
    assert_eq!(
        markdown,
        format!("{}x\n{}after\n", "> ".repeat(LIMIT), "> ".repeat(LIMIT - 1))
    );
    let two = format!(
        "{}<b><i>x</i></b></blockquote>after",
        "<blockquote>".repeat(LIMIT)
    );
    assert_eq!(html_to_markdown(&two), markdown);
}

#[test]
fn an_autolink_around_the_links_takes_one_of_their_levels() {
    let inner = format!("{}x@y{}", "[".repeat(LIMIT + 10), "](u)".repeat(LIMIT + 10));
    let html = markdown_to_html(&format!("<{inner}>"));
    assert_eq!(html.matches("<a href=\"u\">").count(), LIMIT - 1);
}
