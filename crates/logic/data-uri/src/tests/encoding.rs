//! A file read as a data URI.

use super::*;

#[test]
fn a_png_is_a_data_uri_with_an_img_tag_and_a_css_url() {
    let result = encode_file("test.png", "image/png", &png_bytes());
    let uri = format!("data:image/png;base64,{PNG}");
    assert_eq!(result.data_uri, uri);
    assert_eq!(result.encoded_size, uri.len() as u64);
    assert_eq!(result.original_size, 70);
    assert_eq!(result.mime_type, "image/png");
    assert_eq!(result.file_name, "test.png");
    assert!(result.is_image);
    assert!(!result.is_large_file);
    assert_eq!(
        result.html_img_tag,
        Some(format!("<img src=\"{uri}\" alt=\"test.png\" />"))
    );
    assert_eq!(result.css_url, Some(format!("url('{uri}')")));
}

#[test]
fn a_file_with_no_type_is_a_stream_of_octets() {
    let result = encode_file("large-file.bin", "", &[0, 1, 2]);
    assert_eq!(result.mime_type, "application/octet-stream");
    assert_eq!(result.data_uri, "data:application/octet-stream;base64,AAEC");
    assert!(!result.is_image);
    assert_eq!(result.html_img_tag, None);
    assert_eq!(result.css_url, None);
}

#[test]
fn an_empty_file_has_a_uri_with_no_data() {
    let result = encode_file("empty.txt", "text/plain", &[]);
    assert_eq!(result.data_uri, "data:text/plain;base64,");
    assert_eq!(result.original_size, 0);
}

#[test]
fn a_font_takes_a_css_url_and_no_img_tag() {
    let result = encode_file("a.woff2", "font/woff2", b"wOF2");
    assert!(result.css_url.is_some());
    assert_eq!(result.html_img_tag, None);
}

#[test]
fn a_file_over_30_kilobytes_is_large() {
    let at = vec![0; 30 * 1024];
    let over = vec![0; 30 * 1024 + 1];
    assert!(!encode_file("a.bin", "", &at).is_large_file);
    assert!(encode_file("a.bin", "", &over).is_large_file);
    // 31 KB, as the journey adds it.
    assert!(
        encode_file(
            "large-file.bin",
            "application/octet-stream",
            &vec![0; 31 * 1024]
        )
        .is_large_file
    );
}

#[test]
fn the_name_in_the_tag_has_its_markup_as_entities() {
    let result = encode_file("a&b<c>\"d'.png", "image/png", b"x");
    let tag = result.html_img_tag.unwrap();
    assert!(tag.ends_with("alt=\"a&amp;b&lt;c&gt;&quot;d&#39;.png\" />"));
    assert_eq!(result.file_name, "a&b<c>\"d'.png");
}

#[test]
fn a_file_over_256_mebibytes_is_not_read() {
    assert!(can_read(0));
    assert!(can_read(256 * 1024 * 1024));
    assert!(!can_read(256 * 1024 * 1024 + 1));
}
