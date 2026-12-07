//! What is checked before the worker is called.

use super::super::source::{ToMarkdown, markdown_of};

const SAME: ToMarkdown = |source| Ok(source.to_owned());

fn too_large(bytes: usize) -> Result<Option<String>, String> {
    Err(format!(
        "Input too large ({bytes} bytes). Maximum is 262144 bytes."
    ))
}

#[test]
fn a_source_that_javascript_trims_to_nothing_is_not_converted() {
    let never: ToMarkdown = |_| Err("converted".to_owned());
    for blank in ["", "  \n\t ", "\u{feff}", &" ".repeat(300_000)] {
        assert_eq!(markdown_of(blank, never), Ok(None));
    }
}

#[test]
fn the_limit_counts_utf8_bytes_as_main_does() {
    // Two bytes each: at the limit, and one byte over it.
    let at = "é".repeat(131_072);
    assert_eq!(markdown_of(&at, SAME), Ok(Some(at.clone())));
    assert_eq!(markdown_of(&(at + "x"), SAME), too_large(262_145));
    // Within the limit in UTF-16 units, and over it in bytes.
    assert_eq!(markdown_of(&"あ".repeat(100_000), SAME), too_large(300_000));
}

#[test]
fn a_source_over_the_limit_is_not_converted() {
    let never: ToMarkdown = |_| Err("converted".to_owned());
    assert_eq!(markdown_of(&"x".repeat(262_145), never), too_large(262_145));
}

#[test]
fn the_markdown_made_is_checked_as_the_source_was() {
    let nothing: ToMarkdown = |_| Ok("\n".to_owned());
    assert_eq!(markdown_of("<div></div>", nothing), Ok(None));
    let longer: ToMarkdown = |_| Ok("x".repeat(262_145));
    assert_eq!(markdown_of("<p>x</p>", longer), too_large(262_145));
    let refused: ToMarkdown = |_| Err("no Markdown for this".to_owned());
    assert_eq!(
        markdown_of("<p>x</p>", refused),
        Err("no Markdown for this".to_owned())
    );
}
