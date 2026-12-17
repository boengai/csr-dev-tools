//! The `image` output, drawn: the preview, the placeholder and the buttons.

use std::rc::Rc;

use super::drawn::Drawn;
use super::*;
use crate::components::field_list::Field;
use crate::shells::transformer::{Image, ImageWithText, Kind};

fn plain(rows: Rc<[Field]>) -> Drawn {
    Drawn::of(Image::DRAW, rows)
}

fn with_text(rows: Rc<[Field]>) -> Drawn {
    Drawn::of(ImageWithText::<Svg>::DRAW, rows)
}

fn none() -> Rc<[Field]> {
    Rc::from([])
}

/// The preview is the image's URL, named by its alt, in a region the
/// contract suite finds: marked as an image, and as holding a value.
#[test]
fn the_preview_is_the_image_named_by_its_alt() {
    let drawn = plain(image(None).into_rows());
    assert_eq!(drawn.attribute("src"), [PNG]);
    assert_eq!(drawn.attribute("alt"), ["QR Code"]);
    assert!(drawn.fixed("data-output-kind", "image"));
    assert!(drawn.fixed("data-slot", "tool-output"));
    assert_eq!(drawn.attribute("data-has-value"), [String::new()]);
    assert!(
        !drawn
            .texts()
            .contains(&"Type text to make a QR code".to_owned())
    );
}

/// With no image: the placeholder, no preview, and a Download that cannot
/// be pressed.
#[test]
fn with_no_image_there_is_the_placeholder_and_a_disabled_download() {
    let drawn = plain(none());
    assert_eq!(drawn.attribute("src"), Vec::<String>::new());
    assert_eq!(drawn.attribute("data-has-value"), Vec::<String>::new());
    assert!(drawn.fixed("data-slot", "output-placeholder"));
    assert!(
        drawn
            .texts()
            .contains(&"Type text to make a QR code".to_owned())
    );
    assert_eq!(
        drawn.attribute("aria-label"),
        ["QR Code", "Download QR Code"]
    );
    assert_eq!(drawn.attribute("disabled"), ["true"]);
}

/// An image with no text form has a Download as wide as the output, with
/// its words, named for the output, and nothing to copy.
#[test]
fn download_is_a_button_with_its_words_and_there_is_no_copy() {
    let drawn = plain(image(None).into_rows());
    assert_eq!(
        drawn.attribute("aria-label"),
        ["QR Code", "Download QR Code"]
    );
    assert_eq!(drawn.attribute("disabled"), ["false"]);
    assert!(drawn.1.texts.contains(&"Download"));
}

/// A Tool with a text form has Copy and an icon Download in the label,
/// and no Download under the preview.
#[test]
fn a_text_form_puts_copy_and_an_icon_download_in_the_label() {
    let drawn = with_text(image(Some("<svg/>")).into_rows());
    assert_eq!(
        drawn.attribute("aria-label"),
        ["QR Code", "Copy SVG to clipboard", "Download QR Code"]
    );
    assert_eq!(drawn.attribute("disabled"), ["false", "false"]);
    assert!(!drawn.1.texts.contains(&"Download"));
}

/// The same two buttons are there while there is no image, both disabled.
#[test]
fn the_empty_state_of_a_text_form_has_both_buttons_disabled() {
    let drawn = with_text(none());
    assert_eq!(
        drawn.attribute("aria-label"),
        ["QR Code", "Copy SVG to clipboard", "Download QR Code"]
    );
    assert_eq!(drawn.attribute("disabled"), ["true", "true"]);
    assert_eq!(drawn.attribute("src"), Vec::<String>::new());
}

/// An image with a text form but no text to copy has Copy disabled.
#[test]
fn copy_is_disabled_for_an_image_with_no_text() {
    let drawn = with_text(image(None).into_rows());
    assert_eq!(drawn.attribute("disabled"), ["true", "false"]);
}

/// What a Tool puts in the preview's attributes is text, never markup.
#[test]
fn a_hostile_alt_and_src_are_attribute_text() {
    let hostile = "\"><script>alert(1)</script>";
    let drawn = plain(TransformerImage::new(hostile, "qr-code.png", hostile).into_rows());
    assert_eq!(drawn.attribute("alt"), [hostile]);
    assert_eq!(drawn.attribute("src"), [hostile]);
    assert!(!drawn.texts().iter().any(|text| text.contains("<script>")));
}
