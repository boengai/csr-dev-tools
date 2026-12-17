//! What `main`'s `src/utils/base64.spec.ts` and the `isValidBase64` cases of
//! `src/utils/validation.spec.ts` say, and the edges of `atob` and
//! `TextDecoder` the Tool depends on.

use super::*;

// --- encodeBase64 ---

#[test]
fn ascii_text_is_encoded() {
    assert_eq!(encode("Hello, World!"), "SGVsbG8sIFdvcmxkIQ==");
}

#[test]
fn unicode_text_is_encoded_as_utf8() {
    assert_eq!(encode("こんにちは"), "44GT44KT44Gr44Gh44Gv");
}

#[test]
fn an_emoji_is_encoded_as_four_bytes() {
    assert_eq!(encode("🚀"), "8J+agA==");
}

#[test]
fn nothing_encodes_to_nothing() {
    assert_eq!(encode(""), "");
}

#[test]
fn whitespace_is_encoded_like_any_text() {
    assert_eq!(encode("   "), "ICAg");
}

#[test]
fn a_rest_of_one_byte_is_padded_with_two_and_of_two_bytes_with_one() {
    assert_eq!(encode("f"), "Zg==");
    assert_eq!(encode("fo"), "Zm8=");
    assert_eq!(encode("foo"), "Zm9v");
    assert_eq!(encode("foob"), "Zm9vYg==");
    assert_eq!(encode("fooba"), "Zm9vYmE=");
    assert_eq!(encode("foobar"), "Zm9vYmFy");
}

#[test]
fn the_last_two_characters_of_the_alphabet_are_plus_and_slash() {
    assert_eq!(encode(">>>"), "Pj4+");
    assert_eq!(encode("???"), "Pz8/");
}

#[test]
fn a_large_text_is_encoded_and_decodes_back() {
    let large = "a".repeat(10240);
    let encoded = encode(&large);
    assert_eq!(encoded.len(), 10240_usize.div_ceil(3) * 4);
    assert_eq!(decode(&encoded).unwrap(), large);
}

// --- decodeBase64 ---

#[test]
fn single_padding_decodes() {
    assert_eq!(decode("SGVsbG8=").unwrap(), "Hello");
}

#[test]
fn double_padding_decodes() {
    assert_eq!(decode("dGVzdA==").unwrap(), "test");
}

#[test]
fn text_without_padding_decodes() {
    assert_eq!(decode("Zm9v").unwrap(), "foo");
}

#[test]
fn a_missing_pad_is_forgiven_as_atob_forgives_it() {
    assert_eq!(decode("SGVsbG8").unwrap(), "Hello");
    assert_eq!(decode("dGVzdA").unwrap(), "test");
}

#[test]
fn unicode_and_emoji_round_trip() {
    for original in ["こんにちは", "🚀", "🚀🎉", "<>&\"'\n\t", "Hello, World!"] {
        assert_eq!(decode(&encode(original)).unwrap(), original);
    }
}

#[test]
fn a_character_outside_the_alphabet_is_invalid() {
    assert_eq!(decode("!@#$"), Err(InvalidBase64));
    assert_eq!(decode("SGVs\u{e9}bG8="), Err(InvalidBase64));
    assert_eq!(decode("😀😀😀😀"), Err(InvalidBase64));
}

#[test]
fn malformed_padding_is_invalid() {
    assert_eq!(decode("==="), Err(InvalidBase64));
    assert_eq!(decode("A"), Err(InvalidBase64));
    assert_eq!(decode("SGVsbG8=="), Err(InvalidBase64));
    assert_eq!(decode("S=GVsbG8="), Err(InvalidBase64));
}

#[test]
fn spaces_are_dropped_as_atob_drops_them() {
    assert_eq!(decode("SGVs bG8=").unwrap(), "Hello");
    assert_eq!(decode(" S\tG\nV\r\u{c}sbG8= ").unwrap(), "Hello");
}

#[test]
fn the_message_says_what_atob_did() {
    assert_eq!(InvalidBase64.to_string(), "Invalid Base64 input");
}

#[test]
fn bytes_that_are_not_utf8_come_back_as_replacement_characters() {
    // 0xff, then 0xc3 0x28 (a lead without its continuation), then "A".
    assert_eq!(decode("/8MoQQ==").unwrap(), "\u{fffd}\u{fffd}(A");
    // A three-byte lead cut short by the end.
    assert_eq!(decode("4oA=").unwrap(), "\u{fffd}");
}

#[test]
fn a_leading_byte_order_mark_is_dropped_and_another_is_kept() {
    assert_eq!(decode("77u/SGk=").unwrap(), "Hi");
    assert_eq!(decode("77u/77u/").unwrap(), "\u{feff}");
    assert_eq!(decode("SGn vu78=").unwrap(), "Hi\u{feff}");
}

#[test]
fn bits_past_the_last_whole_byte_are_dropped_not_checked() {
    // "Zh==" has stray bits, as "Zg==" does not; atob reads both as "f".
    assert_eq!(decode("Zh==").unwrap(), "f");
    assert_eq!(decode("Zm9").unwrap(), "fo");
}

// --- isValidBase64 ---

#[test]
fn valid_text_with_padding_is_valid() {
    assert!(is_valid("SGVsbG8="));
    assert!(is_valid("dGVzdA=="));
    assert!(is_valid("Zm9v"));
    assert!(is_valid("SGVsbG8gV29ybGQ="));
}

#[test]
fn nothing_is_not_valid() {
    assert!(!is_valid(""));
}

#[test]
fn a_character_outside_the_alphabet_is_not_valid() {
    assert!(!is_valid("!@#$"));
    assert!(!is_valid("SGVs bG8="));
    assert!(!is_valid("SGVsbG8=\n"));
    assert!(!is_valid("SGVs-G8="));
    assert!(!is_valid("😀😀😀😀"));
}

#[test]
fn a_length_that_is_not_a_multiple_of_four_is_not_valid() {
    assert!(!is_valid("abc"));
    assert!(!is_valid("a"));
    assert!(!is_valid("SGVsbG8"));
}

#[test]
fn padding_is_at_most_two_and_only_at_the_end() {
    assert!(!is_valid("A==="));
    assert!(!is_valid("===="));
    assert!(!is_valid("AA=A"));
    assert!(!is_valid("=AAA"));
    assert!(is_valid("AB=="));
    assert!(is_valid("ABC="));
}

// --- the bytes under encode and decode ---

#[test]
fn btoa_writes_any_byte_not_only_utf8() {
    assert_eq!(btoa(&[0xff]), "/w==");
    assert_eq!(btoa(&[0x00, 0x01, 0xfe, 0xff]), "AAH+/w==");
    assert_eq!(btoa(&[]), "");
    assert_eq!(btoa("fo".as_bytes()), encode("fo"));
}

#[test]
fn atob_gives_the_bytes_whatever_they_hold() {
    assert_eq!(atob("/w=="), Ok(vec![0xff]));
    assert_eq!(atob("AAH+/w=="), Ok(vec![0x00, 0x01, 0xfe, 0xff]));
    assert_eq!(atob(""), Ok(vec![]));
}

#[test]
fn atob_is_forgiving_and_rejects_what_atob_rejects() {
    assert_eq!(atob(" /w\n=\t="), Ok(vec![0xff]));
    assert_eq!(atob("/w"), Ok(vec![0xff]));
    assert_eq!(atob("/"), Err(InvalidBase64));
    assert_eq!(atob("/w=*"), Err(InvalidBase64));
}

#[test]
fn text_of_reads_utf8_replaces_the_ill_formed_and_drops_one_byte_order_mark() {
    assert_eq!(text_of("héllo".as_bytes()), "héllo");
    assert_eq!(text_of(&[0x61, 0xff, 0x62]), "a\u{fffd}b");
    assert_eq!(text_of(&[0xef, 0xbb, 0xbf, 0x61]), "a");
    assert_eq!(text_of(&[0xef, 0xbb, 0xbf, 0xef, 0xbb, 0xbf]), "\u{feff}");
    assert_eq!(text_of(&[]), "");
}
