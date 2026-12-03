//! The large inputs of `html::minify`, in the last test binary: `cargo test`
//! stops at the first binary that fails, so a mutant the quick tests kill never
//! reaches them (and one they cannot kill is not hidden behind a timeout).

use logic_formatter::html::minify;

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
