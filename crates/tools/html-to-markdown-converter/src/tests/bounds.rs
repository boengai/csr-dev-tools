//! What a hostile source costs. `main`'s `markdown` wasm package traps on a
//! document nested a few thousand levels, and stays broken for every later
//! call, and it reads a text of unclosed `[` or backticks once for each of
//! them. These are not compared with `main` (the corpus holds the shapes that
//! are): they hold what the sizes would cost, which a corpus of a few thousand
//! items cannot. A reader that recursed without a bound or went quadratic
//! would not come back from them.

use super::{to_html, to_markdown};

#[test]
fn html_nested_far_past_the_limit_is_converted_without_the_call_stack() {
    for levels in [1_000, 200_000] {
        let nested =
            |open: &str, close: &str| format!("{}x{}", open.repeat(levels), close.repeat(levels));
        assert_eq!(to_markdown(&nested("<div>", "</div>")), "x\n");
        assert_eq!(
            to_markdown(&nested("<b>", "</b>")),
            format!("{0}x{0}\n", "**".repeat(256))
        );
        assert!(to_markdown(&nested("<ul><li>", "</li></ul>")).contains('x'));
        assert!(to_markdown(&nested("<blockquote>", "</blockquote>")).ends_with("> x\n"));
    }
}

#[test]
fn html_nested_to_the_limit_keeps_each_level() {
    let html = format!(
        "{}x{}",
        "<blockquote>".repeat(256),
        "</blockquote>".repeat(256)
    );
    assert_eq!(to_markdown(&html), format!("{}x\n", "> ".repeat(256)));
}

#[test]
fn markdown_nested_far_past_the_limit_is_converted_without_the_call_stack() {
    for levels in [1_000, 200_000] {
        let html = to_html(&format!("{}x", "> ".repeat(levels)));
        assert_eq!(html.matches("<blockquote>").count(), 256);
        assert!(html.contains('x'));
    }
    let links = format!("{}x{}", "[".repeat(10_000), "](u)".repeat(10_000));
    assert_eq!(to_html(&links).matches("<a href=\"u\">").count(), 256);
}

#[test]
fn unclosed_marks_are_read_in_time_in_proportion_to_the_text() {
    let n = 200_000;
    assert_eq!(
        to_html(&"[".repeat(n)),
        format!("<p>{}</p>\n", "[".repeat(n))
    );
    assert_eq!(
        to_html(&format!("a{}b", "`".repeat(n))),
        format!("<p>a{}b</p>\n", "`".repeat(n))
    );
    assert_eq!(
        to_html(&format!("a{}b", " ".repeat(n))),
        format!("<p>a{}b</p>\n", " ".repeat(n))
    );
    assert_eq!(
        to_html(&"<".repeat(n)),
        format!("<p>{}</p>\n", "&lt;".repeat(n))
    );
}

#[test]
fn a_long_closing_tag_over_many_open_elements_is_read_in_time() {
    let html = format!("{}</{}>", "<div>".repeat(30_000), "x".repeat(300_000));
    assert_eq!(to_markdown(&html), "");
}

#[test]
fn a_source_of_a_few_megabytes_is_converted() {
    let paragraph = "word ".repeat(1_000_000);
    let html = to_html(&paragraph);
    assert!(html.starts_with("<p>word word "));
    assert!(html.ends_with("word </p>\n"));
    assert_eq!(html.len(), paragraph.len() + "<p></p>\n".len());
    let markdown = to_markdown(&format!("<p>{paragraph}</p>"));
    assert_eq!(markdown, format!("{}\n", paragraph.trim_end()));
}
