//! What is checked before the worker is called.

use super::super::source::{ToMarkdown, markdown_of};

const SAME: ToMarkdown = |source| Ok(source.to_owned());

fn too_large(units: usize) -> Result<Option<String>, String> {
    Err(format!(
        "Input too large ({units} bytes). Maximum is 262144 bytes."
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
fn the_limit_counts_utf16_units_as_main_does() {
    // Twice the limit in bytes, and at it in units.
    let at = "é".repeat(262_144);
    assert_eq!(markdown_of(&at, SAME), Ok(Some(at.clone())));
    assert_eq!(markdown_of(&(at + "x"), SAME), too_large(262_145));
    // A character outside the basic plane is two units.
    assert_eq!(markdown_of(&"😀".repeat(131_073), SAME), too_large(262_146));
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
