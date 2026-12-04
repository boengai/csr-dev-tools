//! The caption and the file name, as `Base64ToImage.tsx` writes them.

use super::*;

#[test]
fn the_caption_names_the_size_the_format_in_capitals_and_the_bytes() {
    let found = info_of(&sample_uri("image/png", &sample_png(16, 16)));
    assert_eq!(found.caption(), "16\u{d7}16 PNG image, about 63 B");
    assert_eq!(found.filename(), "image.png");
}

/// A PNG with bytes after its end, `length` bytes in all.
fn png_of_length(length: usize) -> String {
    let mut bytes = sample_png(2, 2);
    bytes.resize(length, 7);
    encode(&bytes)
}

#[test]
fn a_size_is_written_as_a_file_size_is() {
    // Three bytes make four characters, which `main` takes back as three.
    for (length, text) in [
        (63, "63 B"),
        (1023, "1023 B"),
        (1024, "1.0 KB"),
        (1_048_575, "1024.0 KB"),
        (1_048_576, "1.0 MB"),
    ] {
        let found = info_of(&png_of_length(length));
        assert_eq!(
            found.caption(),
            format!("2\u{d7}2 PNG image, about {text}"),
            "{length}"
        );
    }
}

#[test]
fn an_svg_is_named_svg_and_a_format_in_capitals_is_not_changed_for_the_file() {
    let svg =
        "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='3' height='4'/>";
    let found = info_of(svg);
    assert_eq!(found.format, "svg");
    assert_eq!(found.filename(), "image.svg");
    assert!(found.caption().starts_with("3\u{d7}4 SVG image"));
    let upper = info_of(&sample_uri("image/PNG", &sample_png(3, 2)));
    assert_eq!(upper.filename(), "image.PNG");
    assert!(upper.caption().contains(" PNG image"));
}

#[test]
fn the_data_uri_is_what_the_image_is_drawn_from() {
    let uri = sample_uri("image/png", &sample_png(3, 2));
    assert_eq!(info_of(&format!("  {uri}  ")).data_uri, uri);
}

#[test]
fn a_text_over_the_limit_is_refused_and_one_at_it_is_read() {
    let padding = MAX_SOURCE_BYTES;
    assert_eq!(base64_to_image_info(&"A".repeat(padding + 1)), None);
    let png = encode(&sample_png(3, 2));
    // A PNG's Base64 and then blanks, up to the limit: trimmed first, so it is read.
    let blanks = " ".repeat(padding - png.len());
    assert!(base64_to_image_info(&format!("{png}{blanks}")).is_some());
    let long = format!("{png}{}", "=".repeat(padding));
    assert_eq!(base64_to_image_info(&long), None);
}
