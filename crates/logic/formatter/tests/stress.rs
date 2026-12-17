//! The large inputs of `html::minify`, in the last test binary: `cargo test`
//! stops at the first binary that fails, so a mutant the quick tests kill never
//! reaches them (and one they cannot kill is not hidden behind a timeout).

use logic_formatter::html::minify;
use logic_formatter::{css, html, js};

// Before the split, the earlier `</pre>` made the minifier trap. The twenty `İ`
// are each a byte longer in lowercase, more than the block's length, so offsets
// from a fully lowercased copy miss both tags and find them again on every retry.
#[test]
fn minify_takes_a_block_once_after_many_characters_that_grow_in_lowercase() {
    let grown = "\u{130}".repeat(20);
    let long = "y".repeat(100_000);
    let input = format!("<!-- </pre> --><h1>{grown}</h1><pre>  a  </pre><p>{long}   z</p>");
    let expected = format!("<h1>{grown}</h1><pre>  a  </pre><p>{long} z</p>");
    assert_eq!(minify(&input), expected);
}

#[test]
fn minify_finishes_on_many_unclosed_tags_and_comment_openers() {
    let _ = minify(&"<pre ".repeat(20_000));
    let _ = minify(&"<pre>".repeat(20_000));
    let openers = "<!--".repeat(50_000);
    assert_eq!(minify(&openers), openers);
    assert!(minify(&format!("{openers}<pre>  a  </pre>")).ends_with("<pre>  a  </pre>"));
}

#[test]
fn minify_never_traps_or_leaks_a_placeholder_on_tag_soup() {
    const PIECES: [&str; 14] = [
        "<pre>",
        "</pre>",
        "<script>",
        "</script>",
        "<style>",
        "</style>",
        "<code>",
        "</code>",
        "<!--",
        "-->",
        " ",
        "a",
        "\u{130}",
        "<",
    ];
    // Every sequence of up to 5 pieces.
    fn walk(stack: &mut Vec<usize>, seen: &mut usize) {
        let input: String = stack.iter().map(|&i| PIECES[i]).collect();
        let out = minify(&input);
        assert!(
            !out.contains('\0'),
            "leaked placeholder for {input:?}: {out:?}"
        );
        // Without comments in the input, no text is ever dropped.
        if !input.contains("<!--") {
            assert_eq!(
                input.matches('a').count(),
                out.matches('a').count(),
                "lost text for {input:?}: {out:?}"
            );
        }
        *seen += 1;
        if stack.len() == 5 {
            return;
        }
        for i in 0..PIECES.len() {
            stack.push(i);
            walk(stack, seen);
            stack.pop();
        }
    }
    let mut seen = 0;
    walk(&mut Vec::new(), &mut seen);
    assert!(seen > 500_000);
}

/// 64 levels of two spaces and a few bytes of text for each opener.
#[test]
fn a_deep_input_makes_output_in_proportion_to_its_length() {
    let n = 32_000;
    for (input, out) in [
        ("a{".repeat(n), css::format(&"a{".repeat(n), 2, false)),
        (
            "<div>".repeat(n),
            html::format(&"<div>".repeat(n), 2, false),
        ),
        ("{".repeat(n), js::format(&"{".repeat(n), 2, false)),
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
    assert_eq!(html::format(&"<".repeat(k), 2, false).len(), 2 * k - 1);
    let k = 50_000;
    assert_eq!(html::format(&"<!--".repeat(k), 2, false).len(), 6 * k - 1);
    assert_eq!(html::format(&"<a '".repeat(k), 2, false).len(), 6 * k - 1);
    assert_eq!(html::format(&"<a ".repeat(k), 2, false).len(), 4 * k - 1);
}

/// What the formatter keeps about the markup goes with the markup, not with the
/// length of the text: one tag and 20 million characters of text.
#[test]
fn a_long_text_with_little_markup_is_read_without_a_table_for_each_character() {
    let text = "a".repeat(20_000_000);
    let out = html::format(&format!("<b>{text}"), 2, false);
    assert_eq!(out.len(), "<b>\n  ".len() + text.len());
}
