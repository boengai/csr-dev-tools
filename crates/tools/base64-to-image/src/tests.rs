//! What the Tool makes of a source.

use super::*;

/// A 1×1 transparent PNG, the one of `e2e/image-tools.spec.ts`.
const PIXEL: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

#[test]
fn a_raw_png_is_the_image_with_its_caption_and_file_name() {
    assert_eq!(
        image(PIXEL),
        Ok(TransformerImage::new(
            "1\u{d7}1 PNG image, about 69 B",
            "image.png",
            format!("data:image/png;base64,{PIXEL}"),
        ))
    );
}

#[test]
fn a_data_uri_is_the_image_as_it_was_typed() {
    let uri = format!("  data:image/png;base64,{PIXEL}\n");
    assert_eq!(
        image(&uri),
        Ok(TransformerImage::new(
            "1\u{d7}1 PNG image, about 69 B",
            "image.png",
            uri.trim(),
        ))
    );
}

#[test]
fn bad_data_is_main_s_one_message() {
    for source in [
        "!!!not-base64!!!",
        "aGVsbG8=",
        "data:image/png;base64,",
        "data:",
    ] {
        assert_eq!(
            image(source),
            Err("Invalid Base64 image data".to_owned()),
            "{source:?}"
        );
    }
}

#[test]
fn text_that_is_too_long_is_refused_whole() {
    let source = "A".repeat(logic_base64_image::MAX_SOURCE_BYTES + 1);
    assert_eq!(image(&source), Err(INVALID.to_owned()));
}

#[test]
fn the_tool_is_the_registry_s() {
    assert_eq!(ToolKey::Base64ToImage.tool().name, "Base64 to Image");
}

#[test]
fn the_tabs_and_line_breaks_of_the_data_reach_the_shell_as_escapes() {
    let uri = "data:image/svg+xml;utf8,<svg\nxmlns=\"http://www.w3.org/2000/svg\"\twidth=\"3\"\rheight=\"4\"/>";
    assert_eq!(
        image(uri),
        Ok(TransformerImage::new(
            "3\u{d7}4 SVG image, about 47 B",
            "image.svg",
            "data:image/svg+xml;utf8,<svg%0Axmlns=\"http://www.w3.org/2000/svg\"%09width=\"3\"%0Dheight=\"4\"/>",
        ))
    );
}

#[test]
fn only_the_data_is_escaped_not_the_head() {
    assert_eq!(
        keep_whitespace("data:image/svg+xml\t;charset=utf-8,a\nb"),
        "data:image/svg+xml\t;charset=utf-8,a%0Ab"
    );
    assert_eq!(keep_whitespace("no comma\n"), "no comma\n");
    assert_eq!(
        keep_whitespace("data:image/png;base64,QUJD"),
        "data:image/png;base64,QUJD"
    );
}
