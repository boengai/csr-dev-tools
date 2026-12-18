//! What is checked before the worker is called.

use super::super::source::{ToMarkdown, markdown_of};

const SAME: ToMarkdown = |source| Ok(source.to_owned());

fn too_large(characters: &str) -> Result<Option<String>, String> {
    Err(format!(
        "Input too large ({characters} characters). Maximum is 262,144 characters."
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
fn the_limit_counts_characters_whatever_their_bytes() {
    // Of one, two, three and four bytes each: at the limit, and one over it.
    for character in ["x", "é", "あ", "🎉"] {
        let at = character.repeat(262_144);
        assert_eq!(markdown_of(&at, SAME), Ok(Some(at.clone())));
        assert_eq!(markdown_of(&(at + character), SAME), too_large("262,145"));
    }
    // Over the old limit in bytes, within the limit in characters.
    let japanese = "あ".repeat(100_000);
    assert_eq!(markdown_of(&japanese, SAME), Ok(Some(japanese.clone())));
    // The count in the message is the characters', grouped by thousands.
    assert_eq!(
        markdown_of(&"あ".repeat(300_000), SAME),
        too_large("300,000")
    );
}

#[test]
fn a_source_over_the_limit_is_not_converted() {
    let never: ToMarkdown = |_| Err("converted".to_owned());
    assert_eq!(
        markdown_of(&"x".repeat(262_145), never),
        too_large("262,145")
    );
}

#[test]
fn the_markdown_made_is_checked_as_the_source_was() {
    let nothing: ToMarkdown = |_| Ok("\n".to_owned());
    assert_eq!(markdown_of("<div></div>", nothing), Ok(None));
    let longer: ToMarkdown = |_| Ok("x".repeat(262_145));
    assert_eq!(markdown_of("<p>x</p>", longer), too_large("262,145"));
    let refused: ToMarkdown = |_| Err("no Markdown for this".to_owned());
    assert_eq!(
        markdown_of("<p>x</p>", refused),
        Err("no Markdown for this".to_owned())
    );
}
