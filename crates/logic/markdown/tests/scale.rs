//! Large inputs, which must cost time in proportion to their size. These are
//! the slowest tests of the crate, and this file is the last of its test
//! binaries on purpose: `cargo test` stops at the first binary that fails, so a
//! mutant that the quick tests kill never reaches them (and one that breaks a
//! scan's progress is not left to run them to a timeout).

use logic_markdown::markdown_to_html;

/// A `<div>` block, so that the whole text reaches the sanitizer as one raw
/// HTML block.
fn block(inner: &str) -> String {
    format!("<div>{inner}</div>")
}

/// No element that the sanitizer strips is left in `html`.
fn assert_stripped(html: &str) {
    let lower = html.to_ascii_lowercase();
    for name in ["script", "form", "style"] {
        assert!(!lower.contains(&format!("<{name}")), "<{name} is left");
    }
}

#[test]
fn openers_with_no_closer_are_linear() {
    let n = 50_000;
    let mut inputs = Vec::new();
    for name in ["script", "form", "style"] {
        for sep in [" ", "\x0c", "\r"] {
            inputs.push(format!("<{name}{sep}>").repeat(n));
        }
        inputs.push(format!("<{name} x=\"y\">").repeat(n));
        inputs.push(format!("<{name}>").repeat(n));
    }
    for input in &inputs {
        assert_stripped(&markdown_to_html(&block(input)));
        assert_stripped(&markdown_to_html(input));
    }
}

#[test]
fn stray_equals_signs_are_linear() {
    let n = 100_000;
    let eq = "=".repeat(n);
    let inputs = [
        format!("<a {eq}>x</a>"),
        format!("<a b{eq}>x</a>"),
        format!("<a {eq}\"{eq}>x</a>"),
        format!("<a b = {eq} c>x</a>"),
        format!("<a {}>x</a>", "= ".repeat(n)),
        format!("<a {}>x</a>", "a=".repeat(n)),
        format!("<svg {eq}>x</svg>"),
        format!("<embed {eq}>"),
    ];
    for input in &inputs {
        let html = markdown_to_html(&block(input));
        // The `<div>` and its closer, and the line end.
        assert!(
            html.len() <= input.len() + "<div></div>\n".len(),
            "{}",
            html.len()
        );
    }
}

/// A block with nothing to strip must not cost an allocation per character or
/// tag: 1 MB of benign HTML, with names that only look like forbidden ones.
#[test]
fn a_large_benign_block_comes_out_as_it_went_in() {
    let unit = "<div class=\"box\" data-src=\"x\"><p>text <a href=\"https://e.x/a?b=1&amp;c=2\">link</a> \
                <img src=\"a.png\" alt=\"x\"> <b>b</b> <styles>s</styles> <basement>q</basement></p>\
                <!-- c --><textarea>a &lt; b</textarea></div>\n";
    let input = unit.repeat(1_000_000 / unit.len() + 1);
    assert!(input.len() >= 1_000_000);
    assert_eq!(markdown_to_html(&input), input);
}
