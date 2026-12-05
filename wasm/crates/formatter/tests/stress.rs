//! Input that is deep or leaves marks open must cost in proportion to its
//! length, not to its square.

use formatter::{format_css, format_html, format_js};

/// 64 levels of two spaces and a few bytes of text for each opener.
#[test]
fn a_deep_input_makes_output_in_proportion_to_its_length() {
    let n = 32_000;
    for (input, out) in [
        ("a{".repeat(n), format_css(&"a{".repeat(n), 2, false)),
        ("<div>".repeat(n), format_html(&"<div>".repeat(n), 2, false)),
        ("{".repeat(n), format_js(&"{".repeat(n), 2, false)),
    ] {
        assert!(
            out.len() < 140 * input.len(),
            "{} for {}",
            out.len(),
            input.len()
        );
    }
}

/// A `<` that nothing closes is read once, not once from every `<` before it.
#[test]
fn marks_that_nothing_closes_are_read_once() {
    let k = 200_000;
    assert_eq!(format_html(&"<".repeat(k), 2, false).len(), 2 * k - 1);
    let k = 50_000;
    assert_eq!(format_html(&"<!--".repeat(k), 2, false).len(), 6 * k - 1);
    assert_eq!(format_html(&"<a '".repeat(k), 2, false).len(), 6 * k - 1);
    assert_eq!(format_html(&"<a ".repeat(k), 2, false).len(), 4 * k - 1);
}

/// What the formatter keeps about the markup goes with the markup, not with the
/// length of the text: one tag and 20 million characters of text.
#[test]
fn a_long_text_with_little_markup_is_read_without_a_table_for_each_character() {
    let text = "a".repeat(20_000_000);
    let out = format_html(&format!("<b>{text}"), 2, false);
    assert_eq!(out.len(), "<b>\n  ".len() + text.len());
}
