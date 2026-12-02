//! The file a data URI decodes to, and its name.

use super::*;

#[test]
fn the_extension_is_the_subtype() {
    assert_eq!(extension("image/png"), "png");
    assert_eq!(extension("application/json"), "json");
}

#[test]
fn three_subtypes_are_renamed() {
    assert_eq!(extension("image/svg+xml"), "svg");
    assert_eq!(extension("text/javascript"), "js");
    assert_eq!(extension("text/plain"), "txt");
}

#[test]
fn a_type_with_no_subtype_is_a_bin() {
    assert_eq!(extension("nothing"), "bin");
    assert_eq!(extension("text/"), "");
    assert_eq!(extension("a/b/c"), "b");
}

#[test]
fn base64_data_is_decoded_to_its_bytes() {
    assert_eq!(
        file_bytes("data:text/plain;base64,SGVsbG8="),
        Some(b"Hello".to_vec())
    );
    assert_eq!(
        file_bytes(&format!("data:image/png;base64,{PNG}")),
        Some(png_bytes())
    );
}

#[test]
fn other_data_is_percent_decoded() {
    assert_eq!(
        file_bytes("data:text/plain;charset=utf-8,Hello%20W%C3%B6rld"),
        Some("Hello Wörld".as_bytes().to_vec())
    );
    assert_eq!(file_bytes("data:text/plain;x,100%"), Some(b"100%".to_vec()));
    assert_eq!(
        file_bytes("data:text/plain;x,%zz%4"),
        Some(b"%zz%4".to_vec())
    );
}

#[test]
fn a_failure_is_none() {
    assert_eq!(file_bytes("data:text/plain;base64,a"), None);
    assert_eq!(file_bytes("data:text/plain;base64,@@@@"), None);
    assert_eq!(file_bytes("not a data uri"), None);
}

#[test]
fn a_hash_ends_the_data() {
    assert_eq!(
        file_bytes("data:text/plain;x,abc#def"),
        Some(b"abc".to_vec())
    );
}

#[test]
fn the_first_comma_ends_the_head() {
    assert_eq!(
        file_bytes("data:te,xt/plain;base64,SGVsbG8="),
        Some(b"xt/plain;base64,SGVsbG8=".to_vec())
    );
}
