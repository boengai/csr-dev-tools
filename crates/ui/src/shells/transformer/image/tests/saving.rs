//! What a data URL gives Download, and what Download hands the browser.

use super::*;
use crate::shells::transformer::image::data_url::decode;
use crate::shells::transformer::image::download::download;

#[test]
fn base64_gives_its_type_and_bytes() {
    assert_eq!(
        decode("data:image/png;base64,SGVsbG8="),
        Some(("image/png".to_owned(), b"Hello".to_vec()))
    );
}

/// `atob` skips white space and takes data with no padding.
#[test]
fn base64_skips_white_space_and_needs_no_padding() {
    let (_, bytes) = decode("data:image/png;base64,SGVs\n bG8").expect("base64");
    assert_eq!(bytes, b"Hello");
    let (_, bytes) = decode("data:image/png;base64,SGVsbA").expect("base64");
    assert_eq!(bytes, b"Hell");
}

#[test]
fn base64_that_is_not_base64_is_nothing() {
    for url in [
        "data:image/png;base64,SGV*",
        "data:image/png;base64,SGVsbG8=x",
        // One sextet is not a byte.
        "data:image/png;base64,S",
        "data:image/png;base64,SGVsbG8Xa",
    ] {
        assert_eq!(decode(url), None, "{url}");
    }
}

/// A parameter and the case of `base64` are the URL's own business.
#[test]
fn a_parameter_and_the_case_of_base64_do_not_matter() {
    let (mime_type, bytes) =
        decode("data:image/svg+xml;charset=utf-8;BASE64,PHN2Zz4=").expect("base64");
    assert_eq!(
        (mime_type.as_str(), bytes.as_slice()),
        ("image/svg+xml", &b"<svg>"[..])
    );
}

#[test]
fn percent_encoded_data_is_its_bytes() {
    let (mime_type, bytes) = decode("data:image/svg+xml,%3Csvg%3E ok").expect("data");
    assert_eq!(mime_type, "image/svg+xml");
    assert_eq!(bytes, b"<svg> ok");
}

/// A `%` that is not followed by two hex digits is a `%`: an SVG's
/// `width="100%"` is one, and `%+A` is not the byte 0x0A.
#[test]
fn a_percent_sign_without_two_hex_digits_is_itself() {
    for (url, expected) in [
        ("data:a/b,100%", &b"100%"[..]),
        ("data:a/b,%4", b"%4"),
        ("data:a/b,%zz", b"%zz"),
        ("data:a/b,%+A", b"%+A"),
        ("data:a/b,%é", "%é".as_bytes()),
        ("data:a/b,%e9", &[0xe9]),
    ] {
        assert_eq!(decode(url).expect(url).1, expected, "{url}");
    }
}

#[test]
fn what_is_not_a_data_url_is_nothing() {
    for url in [
        "",
        "image.png",
        "https://example.com/a.png",
        "data:image/png",
    ] {
        assert_eq!(decode(url), None, "{url}");
    }
}

#[test]
fn a_url_with_no_type_is_bytes_of_no_type() {
    assert_eq!(
        decode("data:;base64,AAAA"),
        Some(("application/octet-stream".to_owned(), vec![0, 0, 0]))
    );
}

/// Download hands the browser the bytes, their type and the name.
#[test]
fn download_hands_over_the_bytes_the_type_and_the_name() {
    let rows = with_src("data:image/png;base64,SGVsbG8=").into_rows();
    let mut saved = Vec::new();
    let took = download(
        &ImageView::of(&rows).expect("an image"),
        |bytes, mime, name| {
            saved.push((bytes.to_vec(), mime.to_owned(), name.to_owned()));
            true
        },
    );
    assert!(took);
    assert_eq!(
        saved,
        [(
            b"Hello".to_vec(),
            "image/png".to_owned(),
            "qr-code.png".to_owned()
        )]
    );
}

/// An image with no bytes to give is not saved, and one the browser
/// refuses is a failure too.
#[test]
fn a_url_with_no_bytes_is_not_saved_and_a_refusal_is_a_failure() {
    let rows = with_src("https://example.com/a.png").into_rows();
    let view = ImageView::of(&rows).expect("an image");
    assert!(!download(&view, |_, _, _| panic!("nothing to save")));
    let rows = image(None).into_rows();
    let view = ImageView::of(&rows).expect("an image");
    assert!(!download(&view, |_, _, _| false));
}

/// What follows `#` is a fragment, which the browser does not read as data.
#[test]
fn a_fragment_is_not_data() {
    let (_, bytes) = decode("data:image/png;base64,SGVsbG8=#frag").expect("base64");
    assert_eq!(bytes, b"Hello");
    let (_, bytes) = decode("data:image/svg+xml,%3Csvg%3E#top").expect("data");
    assert_eq!(bytes, b"<svg>");
}

/// The browser percent-decodes the data before it reads base64, so padding
/// written `%3D` is padding.
#[test]
fn escaped_base64_padding_is_padding() {
    let (_, bytes) = decode("data:image/png;base64,SGVsbG8%3D").expect("base64");
    assert_eq!(bytes, b"Hello");
}

/// The browser's URL parser drops tabs and line breaks and reads the scheme in
/// any case, so what it previews is what Download saves.
#[test]
fn the_url_is_read_as_the_browser_reads_it() {
    let (_, bytes) = decode("DATA:image/svg+xml,%3C\nsvg%3E").expect("data");
    assert_eq!(bytes, b"<svg>");
    let (_, bytes) = decode("data:image/png;base64,SGVs\tbG8=").expect("base64");
    assert_eq!(bytes, b"Hello");
}

/// `;base64` is the base64 marker only as the last parameter.
#[test]
fn base64_counts_only_as_the_last_parameter() {
    let (mime_type, bytes) =
        decode("data:image/svg+xml;base64;charset=utf-8,%3Csvg%3E").expect("data");
    assert_eq!(
        (mime_type.as_str(), bytes.as_slice()),
        ("image/svg+xml", &b"<svg>"[..])
    );
}
