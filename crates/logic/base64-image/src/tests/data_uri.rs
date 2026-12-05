//! A data URI's bytes, as a browser's `fetch` reads them.

use super::*;
use crate::data::read;

fn bytes_of(uri: &str) -> Option<Vec<u8>> {
    read(uri).map(|(bytes, _)| bytes)
}

#[test]
fn percent_escapes_are_bytes_and_anything_else_is_as_it_was() {
    assert_eq!(
        bytes_of("data:,%41%7a%FF%00"),
        Some(vec![0x41, 0x7a, 0xff, 0])
    );
    assert_eq!(bytes_of("data:,%4"), Some(b"%4".to_vec()));
    assert_eq!(bytes_of("data:,%"), Some(b"%".to_vec()));
    assert_eq!(bytes_of("data:,%zz%4z%z4"), Some(b"%zz%4z%z4".to_vec()));
    assert_eq!(bytes_of("data:,%%41"), Some(b"%A".to_vec()));
    assert_eq!(bytes_of("data:,a%2Fb%2fc"), Some(b"a/b/c".to_vec()));
    assert_eq!(bytes_of("data:,%+1"), Some(b"%+1".to_vec()));
    assert_eq!(
        bytes_of("data:,\u{e9}%C3%A9"),
        Some("\u{e9}\u{e9}".as_bytes().to_vec())
    );
    assert_eq!(bytes_of("data:,"), Some(Vec::new()));
}

#[test]
fn the_url_ends_at_a_hash_and_the_head_at_the_first_comma() {
    assert_eq!(bytes_of("data:,a,b#c,d"), Some(b"a,b".to_vec()));
    assert_eq!(bytes_of("data:#,a"), None);
    assert_eq!(bytes_of("data:text/plain"), None);
    assert_eq!(bytes_of("data,a"), None);
    assert_eq!(bytes_of("DATA:,a"), None);
    assert_eq!(bytes_of(" data:,a"), None);
}

#[test]
fn a_head_that_ends_in_base64_after_a_semicolon_makes_the_data_base64() {
    for head in ["", "text/plain", "image/png", ";charset=x", "a;b"] {
        for suffix in [";base64", " ;base64", ";BASE64", ";Base64"] {
            assert_eq!(
                bytes_of(&format!("data:{head}{suffix},AQID")),
                Some(vec![1, 2, 3]),
                "{head}{suffix}"
            );
        }
    }
    // Without the semicolon it is not Base64 and the data is its own bytes.
    for head in [
        "base64",
        "image/png-base64",
        "xbase64",
        ";x base64",
        "base64x",
    ] {
        assert_eq!(
            bytes_of(&format!("data:{head},AQID")),
            Some(b"AQID".to_vec()),
            "{head}"
        );
    }
    assert_eq!(
        bytes_of("data: ;base64 ,AQID"),
        Some(vec![1, 2, 3]),
        "spaces round the head"
    );
}

#[test]
fn base64_is_atob_of_the_percent_decoded_text() {
    assert_eq!(bytes_of("data:;base64,AQID"), Some(vec![1, 2, 3]));
    assert_eq!(bytes_of("data:;base64,%41%51%49%44"), Some(vec![1, 2, 3]));
    assert_eq!(bytes_of("data:;base64,A Q\tI\nD\r"), Some(vec![1, 2, 3]));
    assert_eq!(bytes_of("data:;base64,AQI="), Some(vec![1, 2]));
    assert_eq!(bytes_of("data:;base64,AQI"), Some(vec![1, 2]));
    assert_eq!(bytes_of("data:;base64,A"), None);
    assert_eq!(bytes_of("data:;base64,AQ=D"), None);
    assert_eq!(bytes_of("data:;base64,AQ-_"), None);
    assert_eq!(bytes_of("data:;base64,\u{e9}"), None);
    assert_eq!(bytes_of("data:;base64,"), Some(Vec::new()));
}

#[test]
fn the_type_is_svg_only_by_its_essence() {
    for (head, svg) in [
        ("image/svg+xml", true),
        ("IMAGE/SVG+XML", true),
        ("image/svg+xml;charset=utf-8", true),
        ("image/svg+xml;base64", true),
        ("image/svg+xml ;base64", true),
        (" image/svg+xml ", true),
        ("image/svg+xml\t", false),
        ("image/svg+xml\n", false),
        ("image/svg", false),
        ("image/svg+xml+x", false),
        ("text/image/svg+xml", false),
        (";image/svg+xml", false),
        ("", false),
    ] {
        assert_eq!(
            read(&format!("data:{head},")).map(|(_, svg)| svg),
            Some(svg),
            "{head:?}"
        );
    }
}
