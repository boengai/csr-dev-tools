//! `detectFormatFromBase64`, the format of the text and the size `main` guesses.

use super::*;

#[test]
fn each_magic_prefix_names_its_format() {
    for (base64, format) in [
        ("iVBORw0KGgoAAAANSUhEUg", "png"),
        ("/9j/4AAQSkZJRgABAQ", "jpeg"),
        ("R0lGODlhAQABAIAAAP", "gif"),
        ("UklGRlYAAABXRUJQ", "webp"),
        ("Qk0AAAAAAAAANAA", "bmp"),
        ("PHN2ZyB4bWxucz0i", "svg+xml"),
        ("PD94bWwgdmVyc2lvbj0i", "svg+xml"),
    ] {
        assert_eq!(detect_format(base64), Some(format), "{base64}");
    }
    assert_eq!(detect_format("AAAAAAAAAA"), None);
    assert_eq!(detect_format(""), None);
    assert_eq!(detect_format("iVBO"), None);
    assert_eq!(detect_format(" iVBOR"), None);
}

#[test]
fn a_raw_text_is_typed_by_its_prefix_and_is_a_png_when_it_has_none() {
    let png = encode(&sample_png(3, 2));
    assert_eq!(
        info_of(&png).data_uri,
        format!("data:image/png;base64,{png}")
    );
    let svg = encode(b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"5\"/>");
    let found = info_of(&svg);
    assert_eq!(found.data_uri, format!("data:image/svg+xml;base64,{svg}"));
    assert_eq!(
        (found.format.as_str(), found.width, found.height),
        ("svg", 4, 5)
    );
    // Bytes of one format under another's prefix are taken for it, and not loaded.
    assert_eq!(base64_to_image_info(&encode(b"hello world")), None);
}

#[test]
fn a_data_uri_names_its_own_format_in_the_case_it_was_written() {
    let bytes = sample_png(3, 2);
    for (mime, format) in [
        ("image/png", "png"),
        ("image/PNG", "PNG"),
        ("image/jpeg", "jpeg"),
        ("image/x-icon", "x-icon"),
        ("image/svg+xml", "svg+xml"),
    ] {
        let found = base64_to_image_info(&sample_uri(mime, &bytes));
        // Of these only an SVG type refuses the PNG's bytes.
        assert_eq!(
            found.map(|info| info.format),
            (format != "svg+xml").then(|| format.to_owned()),
            "{mime}"
        );
    }
}

#[test]
fn a_data_uri_of_another_type_takes_the_format_of_its_data() {
    let png = encode(&sample_png(3, 2));
    for uri in [
        format!("data:text/plain;base64,{png}"),
        format!("data:;base64,{png}"),
        format!("data:image/;base64,{png}"),
        format!("data:image/png,{png}")
            .replacen(',', ";base64,", 1)
            .replace("image/png", "image"),
    ] {
        // Only the type `image/<name>;` names the format.
        assert_eq!(
            base64_to_image_info(&uri).map(|info| info.format),
            Some("png".to_owned()),
            "{uri}"
        );
    }
    let untyped = format!(
        "data:;base64,{}",
        encode(&sample_png(3, 2)).replacen("iVBOR", "AAAAA", 1)
    );
    assert_eq!(base64_to_image_info(&untyped), None);
    assert_eq!(declared_format("data:image/png;base64,"), Some("png"));
    assert_eq!(declared_format("data:image/;base64,"), None);
    assert_eq!(declared_format("data:image/png,"), None);
    assert_eq!(declared_format("data:text/png;base64,"), None);
    assert_eq!(declared_format("data:image/a,b;c"), Some("a,b"));
}

#[test]
fn the_size_is_three_quarters_of_the_text_the_comma_splits_off() {
    let png = sample_png(3, 2);
    let base64 = encode(&png);
    let expected = (base64.len() as u64 * 3).div_ceil(4);
    assert_eq!(info_of(&base64).estimated_size, expected);
    assert_eq!(
        info_of(&sample_uri("image/png", &png)).estimated_size,
        expected
    );
    // The text after a second comma is not in it: it is no Base64 either way.
    let svg = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='3' height='4'><text>a,\u{1f600}</text></svg>";
    assert_eq!(info_of(svg).estimated_size, 51);
    // A length counts the UTF-16 units that JavaScript does: an emoji is two.
    let segment = "<svg xmlns='http://www.w3.org/2000/svg'><text>\u{1f600}";
    let units = segment.chars().count() as u64 + 1;
    let astral = format!("data:image/svg+xml,{segment},</text></svg>");
    assert_eq!(info_of(&astral).estimated_size, (units * 3).div_ceil(4));
}

#[test]
fn blanks_around_the_text_are_trimmed_as_javascript_trims() {
    let png = encode(&sample_png(3, 2));
    for pad in [
        " ", "\n", "\t\r\n", "\u{a0}", "\u{feff}", "\u{2028}", "\u{3000}",
    ] {
        let found = info_of(&format!("{pad}{png}{pad}"));
        assert_eq!(
            found.data_uri,
            format!("data:image/png;base64,{png}"),
            "{pad:?}"
        );
    }
    // The next line is not a blank to JavaScript, and is no Base64.
    assert_eq!(base64_to_image_info(&format!("\u{85}{png}\u{85}")), None);
}
