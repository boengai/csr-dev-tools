//! What `main`'s `UrlEncoder.tsx` and its journeys do with the source.

use super::*;

#[test]
fn the_modes_are_encode_then_decode() {
    let keys: Vec<_> = MODES.iter().map(|mode| mode.key).collect();
    assert_eq!(keys, ["encode", "decode"]);
}

/// `main` saves a mode's source under `csr-dev-tools-url-encoder-<mode>-source`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-url-encoder-encode-source"),
            Some("csr-dev-tools-url-encoder-decode-source")
        ]
    );
    assert_eq!(
        StorageKey::URL_ENCODER_MODE.as_str(),
        "csr-dev-tools-url-encoder-mode"
    );
}

/// `encodes URL string`, `encoding-tools.spec.ts`.
#[test]
fn the_journeys_input_is_encoded() {
    assert_eq!(
        encode("hello world & foo=bar").unwrap(),
        "hello%20world%20%26%20foo%3Dbar"
    );
}

#[test]
fn the_decode_placeholder_decodes_to_the_encode_placeholder() {
    let (encode_mode, decode_mode) = (&MODES[0], &MODES[1]);
    assert_eq!(
        encode(encode_mode.source_placeholder).unwrap(),
        decode_mode.source_placeholder
    );
    assert_eq!(
        decode(decode_mode.source_placeholder).unwrap(),
        encode_mode.source_placeholder
    );
}

/// The layout contract's bad input, and `main`'s message for it.
#[test]
fn a_broken_escape_says_what_to_enter() {
    assert_eq!(
        decode("%E0%A4%A").unwrap_err(),
        "Enter a valid URL-encoded string (e.g., hello%20world)"
    );
}

#[test]
fn the_entry_returns_the_codec_shells_view() {
    assert!(UrlEncoderDecoderEntry(()).into_element().is_ok());
}
