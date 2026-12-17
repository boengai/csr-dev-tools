//! What `main`'s `EncodingBase64.tsx` and its journeys do with the source.

use super::*;

#[test]
fn the_modes_are_encode_then_decode() {
    let keys: Vec<_> = MODES.iter().map(|mode| mode.key).collect();
    assert_eq!(keys, ["encode", "decode"]);
    let labels: Vec<_> = MODES.iter().map(|mode| mode.label).collect();
    assert_eq!(labels, ["Base64 Encode", "Base64 Decode"]);
}

/// `main` saves a mode's source under `csr-dev-tools-base64-<mode>-source`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-base64-encode-source"),
            Some("csr-dev-tools-base64-decode-source")
        ]
    );
    assert_eq!(
        StorageKey::BASE64_MODE.as_str(),
        "csr-dev-tools-base64-mode"
    );
}

/// `encodes text to base64`, `encoding-tools.spec.ts`.
#[test]
fn the_journeys_input_is_encoded() {
    assert_eq!(
        encode_text("Hello, World!").unwrap(),
        "SGVsbG8sIFdvcmxkIQ=="
    );
}

#[test]
fn the_decode_placeholder_decodes_to_the_encode_placeholder() {
    let (encode_mode, decode_mode) = (&MODES[0], &MODES[1]);
    assert_eq!(
        encode_text(encode_mode.source_placeholder).unwrap(),
        decode_mode.source_placeholder
    );
    assert_eq!(
        decode_text(decode_mode.source_placeholder).unwrap(),
        encode_mode.source_placeholder
    );
}

#[test]
fn what_is_encoded_decodes_back() {
    for text in ["こんにちは", "🚀", "<>&\"'\n\t", "a"] {
        assert_eq!(decode_text(&encode_text(text).unwrap()).unwrap(), text);
    }
}

/// The layout contract's bad input, and `main`'s message for it.
#[test]
fn text_that_is_not_base64_says_what_to_enter() {
    const MESSAGE: &str = "Enter a valid Base64 string (e.g., SGVsbG8=)";
    // The fixture of `e2e/helpers/fixtures.ts`.
    assert_eq!(decode_text("!!!not-base64!!!").unwrap_err(), MESSAGE);
    assert_eq!(decode_text("abc").unwrap_err(), MESSAGE);
    assert_eq!(decode_text("===").unwrap_err(), MESSAGE);
}

/// `atob` drops a space and `base64.spec.ts` says so, but the Tool checks
/// `isValidBase64` first, which does not.
#[test]
fn a_space_or_a_line_break_is_rejected_though_atob_would_drop_it() {
    let rejected = "Enter a valid Base64 string (e.g., SGVsbG8=)";
    assert_eq!(decode_text("SGVs bG8=").unwrap_err(), rejected);
    assert_eq!(decode_text("SGVsbG8=\n").unwrap_err(), rejected);
    assert_eq!(decode("SGVs bG8=").unwrap(), "Hello");
}

#[test]
fn padding_that_is_missing_is_rejected_but_text_that_is_not_utf8_is_not() {
    assert!(decode_text("SGVsbG8").is_err());
    assert_eq!(decode_text("/8MoQQ==").unwrap(), "\u{fffd}\u{fffd}(A");
}
