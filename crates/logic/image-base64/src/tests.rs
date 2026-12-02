//! What `main`'s `src/utils/image-base64.spec.ts` (`formatBase64Size`) and the
//! `formatFileSize` cases of `src/utils/file.spec.ts` say, and what
//! `imageFileToBase64` writes around them.

use super::*;

// --- formatBase64Size ---

#[test]
fn a_short_base64_is_counted_in_chars() {
    assert_eq!(format_base64_size(500), "500 chars");
}

#[test]
fn a_base64_of_kilobytes_has_one_decimal() {
    assert_eq!(format_base64_size(2048), "2.0 KB");
}

#[test]
fn a_base64_of_megabytes_has_one_decimal() {
    assert_eq!(format_base64_size(1024 * 1024 * 2), "2.0 MB");
}

#[test]
fn the_edges_of_chars_and_kilobytes() {
    assert_eq!(format_base64_size(0), "0 chars");
    assert_eq!(format_base64_size(1023), "1023 chars");
    assert_eq!(format_base64_size(1024), "1.0 KB");
}

// --- formatFileSize ---

#[test]
fn bytes_under_a_kilobyte_are_not_converted() {
    assert_eq!(format_file_size(0), "0 B");
    assert_eq!(format_file_size(512), "512 B");
    assert_eq!(format_file_size(1023), "1023 B");
}

#[test]
fn a_kilobyte_and_above_has_one_decimal_of_kb() {
    assert_eq!(format_file_size(1024), "1.0 KB");
    assert_eq!(format_file_size(1536), "1.5 KB");
    assert_eq!(format_file_size(1024 * 1024 - 1), "1024.0 KB");
}

#[test]
fn a_megabyte_and_above_has_one_decimal_of_mb() {
    assert_eq!(format_file_size(1024 * 1024), "1.0 MB");
    assert_eq!(format_file_size(1024 * 1024 * 5 / 2), "2.5 MB");
}

/// `toFixed` takes the larger of two equally near numbers: 1.25 is "1.3", and
/// Rust's `{:.1}` would write "1.2".
#[test]
fn a_tie_rounds_up_as_to_fixed_does() {
    assert_eq!(format_file_size(1280), "1.3 KB");
    assert_eq!(format_file_size(1024 + 768), "1.8 KB");
    assert_eq!(format_file_size(1024 * 1024 * 5 / 4), "1.3 MB");
}

// --- the Base64, the data URI and the tag ---

/// RFC 4648's test vectors, one for each length of a group.
#[test]
fn bytes_are_encoded_padded() {
    for (bytes, text) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(encode(bytes.as_bytes()), text, "{bytes:?}");
    }
}

#[test]
fn every_byte_value_is_encoded() {
    let bytes: Vec<u8> = (0..=255).collect();
    let text = encode(&bytes);
    assert_eq!(text.len(), 344);
    assert!(text.starts_with("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4v"));
    assert!(text.ends_with("/P3+/w=="));
}

#[test]
fn a_png_signature_starts_with_the_pngs_prefix() {
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    assert_eq!(encode(&png), "iVBORw0KGgo=");
}

#[test]
fn a_data_uri_names_the_type() {
    assert_eq!(
        data_uri("image/png", "iVBORw0KGgo="),
        "data:image/png;base64,iVBORw0KGgo="
    );
}

#[test]
fn the_tag_holds_the_data_uri_the_name_and_the_size() {
    assert_eq!(
        html_tag("data:image/png;base64,AA==", "logo.png", 64, 32),
        r#"<img src="data:image/png;base64,AA==" alt="logo.png" width="64" height="32" />"#
    );
}

#[test]
fn the_name_in_the_tag_is_escaped() {
    assert_eq!(
        html_tag("data:x", r#"a&b<c>"d"'e'.png"#, 1, 1),
        r#"<img src="data:x" alt="a&amp;b&lt;c&gt;&quot;d&quot;&#39;e&#39;.png" width="1" height="1" />"#
    );
}

#[test]
fn a_name_with_no_special_character_is_left_alone() {
    assert_eq!(escape("日本語 – ü.png"), "日本語 – ü.png");
}
