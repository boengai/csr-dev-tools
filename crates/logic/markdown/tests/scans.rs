//! Text where marks open and never close, which would be read once for each of
//! them. The scans for a mark's end share a budget in proportion to the text's
//! length, so the time is too, and a text with that many unclosed marks is read
//! as text from there. This file is among the last test binaries because its
//! cases are the slowest: a scan that went quadratic would not come back.

use logic_markdown::markdown_to_html;

fn paragraph(text: &str) -> String {
    format!("<p>{text}</p>\n")
}

#[test]
fn unclosed_marks_come_out_as_the_text_they_were() {
    let n = 200_000;
    for (input, text) in [
        ("[".repeat(n), "[".repeat(n)),
        ("[a](".repeat(n / 4), "[a](".repeat(n / 4)),
        ("![".repeat(n / 2), "![".repeat(n / 2)),
        (format!("a{}", "`".repeat(n)), format!("a{}", "`".repeat(n))),
        (
            format!("a{}b", " ".repeat(n)),
            format!("a{}b", " ".repeat(n)),
        ),
        (
            format!("a{}", "<".repeat(n)),
            format!("a{}", "&lt;".repeat(n)),
        ),
        ("<a@b ".repeat(n / 5), "&lt;a@b ".repeat(n / 5)),
    ] {
        assert_eq!(
            markdown_to_html(&input),
            paragraph(&text),
            "{}",
            input.chars().take(8).collect::<String>()
        );
    }
}

#[test]
fn a_few_unclosed_marks_do_not_hide_the_link_after_them() {
    let input = format!("{}[a](b)", "[".repeat(100));
    assert_eq!(
        markdown_to_html(&input),
        paragraph(&format!("{}<a href=\"b\">a</a>", "[".repeat(100)))
    );
}

#[test]
fn a_text_with_thousands_of_unclosed_marks_reads_what_follows_as_text() {
    let input = format!("{}[a](b)", "[".repeat(3000));
    assert_eq!(
        markdown_to_html(&input),
        paragraph(&format!("{}[a](b)", "[".repeat(3000)))
    );
}

#[test]
fn a_run_of_backticks_is_not_read_again_from_each_of_its_chars() {
    let ticks = "`".repeat(100_000);
    assert_eq!(
        markdown_to_html(&format!("a{ticks}b")),
        paragraph(&format!("a{ticks}b"))
    );
    assert_eq!(
        markdown_to_html(&format!("a{ticks} x {ticks}b")),
        paragraph("a<code>x</code>b")
    );
}

#[test]
fn a_long_run_of_spaces_is_text_and_does_not_hide_what_follows() {
    for spaces in [1, 2, 3, 100, 1_000, 5_000] {
        let gap = " ".repeat(spaces);
        assert_eq!(
            markdown_to_html(&format!("a{gap}b [x](u)")),
            paragraph(&format!("a{gap}b <a href=\"u\">x</a>")),
            "{spaces}"
        );
    }
    // A run that ends the line is still a break, whatever its length.
    for spaces in [2, 3, 1_000] {
        let gap = " ".repeat(spaces);
        assert_eq!(
            markdown_to_html(&format!("a{gap}\nb")),
            paragraph("a<br />\nb"),
            "{spaces}"
        );
    }
    assert_eq!(markdown_to_html("a \nb"), paragraph("a \nb"));
}
