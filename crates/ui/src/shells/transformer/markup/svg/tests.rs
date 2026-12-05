//! SVG Viewer's pane: the check for an `<svg>`, and what it draws before the
//! bridge answers, when it cannot, and for no source.
//!
//! The host has no browser, so no bridge loads and no markup is sanitised
//! here: the passes are checked in the browser (the PR's proof).

use super::super::pane::tests::{Drawn, PAYLOAD};
use super::*;
use crate::shells::transformer::Draw;
use crate::shells::transformer::kind::{Kind, Svg};

const DRAW: Draw = Svg::DRAW;

/// `main`'s `/<svg[\s>]/i`.
#[test]
fn an_svg_start_tag_is_found_as_main_finds_it() {
    for found in [
        "<svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\">",
        "<SVG viewBox=\"0 0 1 1\">",
        "x<sVg\n>",
        "<svg\t",
        "<svg\u{a0}x",
        "<svg\u{feff}",
        "<div></div><svg>",
        "é<svg>",
    ] {
        assert!(has_svg_tag(found), "{found:?}");
    }
    for missing in [
        "",
        "<div>not svg</div>",
        "svg",
        "<svg",
        "<svgx>",
        "<svg:svg>",
        "< svg>",
        "<sv",
        "<é",
        "<svg/>",
    ] {
        assert!(!has_svg_tag(missing), "{missing:?}");
    }
}

/// A source with no markup shows the Tool's placeholder, and Copy and
/// Download cannot be pressed.
#[test]
fn no_source_shows_the_placeholder_and_a_disabled_download() {
    let (first, settled) = Drawn::of(DRAW, "");
    assert!(first.texts().contains(&"Type something".to_owned()));
    assert_eq!(first.attribute("disabled"), ["true", "true"]);
    assert_eq!(
        first.attribute("aria-label"),
        ["Preview", "Download SVG", "Copy Preview to clipboard"]
    );
    assert_eq!(first.attribute("data-has-value"), Vec::<String>::new());
    assert_eq!(first.attribute("data-output-kind"), ["markup"]);
    assert!(settled.texts().is_empty(), "{:?}", settled.texts());
}

/// The bridge has not answered: the pane says it is preparing, shows none of
/// the Tool's markup, and nothing can be copied or downloaded.
#[test]
fn a_source_waiting_for_the_bridge_is_not_shown() {
    let (first, _) = Drawn::of(DRAW, PAYLOAD);
    assert_eq!(first.texts(), ["Preparing the preview…", "Preview"]);
    assert_eq!(first.attribute("role"), ["status"]);
    assert_eq!(first.attribute("disabled"), ["true", "true"]);
    assert_eq!(first.attribute("data-has-value"), Vec::<String>::new());
    assert!(!first.everything().contains("onerror"));
    assert!(!first.everything().contains("<script"));
}

/// The bridge cannot load: an error takes the preview's place, which is not
/// the input error that goes in the status slot.
#[test]
fn a_bridge_that_fails_shows_an_error_and_never_the_markup() {
    let (_, settled) = Drawn::of(DRAW, PAYLOAD);
    let everything = settled.everything();
    assert!(
        settled
            .texts()
            .iter()
            .any(|text| text.contains("The preview could not be made")),
        "{everything}"
    );
    assert_eq!(settled.attribute("role"), ["alert"]);
    assert!(!everything.contains("onerror"), "{everything}");
    assert!(!everything.contains("pwn"), "{everything}");
    assert!(!everything.contains("No <svg>"), "{everything}");
}

/// `main`'s message, which the shell puts in the status slot.
#[test]
fn the_message_is_mains() {
    assert_eq!(
        NO_SVG,
        "No <svg> element found — paste SVG markup that starts with <svg"
    );
}
