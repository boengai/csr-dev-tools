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

/// An SVG data URI of exactly `length` bytes: a comment fills it.
fn svg_uri_of_length(length: usize) -> String {
    let (head, tail) = (
        "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'><!--",
        "--></svg>",
    );
    format!(
        "{head}{}{tail}",
        "a".repeat(length - head.len() - tail.len())
    )
}

#[test]
fn the_limit_is_sixteen_mebibytes() {
    assert_eq!(MAX_SOURCE_BYTES, 16 * 1024 * 1024);
    let refused = "A".repeat(MAX_SOURCE_BYTES + 1);
    assert_eq!(base64_to_image_info(&refused), None);
}

#[test]
fn a_text_over_the_limit_is_refused_and_one_at_it_is_read() {
    let limit = 1000;
    assert!(read(&svg_uri_of_length(limit - 1), limit).is_some());
    assert!(read(&svg_uri_of_length(limit), limit).is_some());
    assert_eq!(read(&svg_uri_of_length(limit + 1), limit), None);
    // The limit is of the text trimmed, as `main` trims it before it reads.
    let blanks = " ".repeat(limit);
    let padded = format!("{blanks}{}{blanks}", svg_uri_of_length(100));
    assert!(read(&padded, limit).is_some());
}
