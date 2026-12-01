//! What `encodeURIComponent` and `decodeURIComponent` do, as `main`'s
//! `UrlEncoder.tsx` and its journeys use them.

use super::*;

#[test]
fn letters_digits_and_the_marks_are_left_as_they_are() {
    let kept = "AZaz09-_.!~*'()";
    assert_eq!(encode_component(kept), kept);
}

#[test]
fn every_other_ascii_character_is_escaped_in_capitals() {
    assert_eq!(
        encode_component(" \"#$%&+,/:;<=>?@[\\]^`{|}\n"),
        "%20%22%23%24%25%26%2B%2C%2F%3A%3B%3C%3D%3E%3F%40%5B%5C%5D%5E%60%7B%7C%7D%0A"
    );
}

/// The journey's input.
#[test]
fn the_journeys_input_is_encoded() {
    assert_eq!(
        encode_component("hello world & foo=bar"),
        "hello%20world%20%26%20foo%3Dbar"
    );
}

/// The placeholder of each mode is the other's result.
#[test]
fn the_placeholders_are_each_others_results() {
    assert_eq!(
        encode_component("hello world&foo=bar"),
        "hello%20world%26foo%3Dbar"
    );
    assert_eq!(
        decode_component("hello%20world%26foo%3Dbar").unwrap(),
        "hello world&foo=bar"
    );
}

#[test]
fn a_character_outside_ascii_is_escaped_byte_by_byte() {
    assert_eq!(encode_component("é"), "%C3%A9");
    assert_eq!(encode_component("€"), "%E2%82%AC");
    assert_eq!(encode_component("😀"), "%F0%9F%98%80");
}

#[test]
fn nothing_encodes_to_nothing() {
    assert_eq!(encode_component(""), "");
    assert_eq!(decode_component("").unwrap(), "");
}

#[test]
fn escapes_decode_in_either_case() {
    assert_eq!(decode_component("%2f%2F%e2%82%Ac").unwrap(), "//€");
}

/// `decodeURIComponent` decodes the reserved characters too, which
/// `decodeURI` keeps.
#[test]
fn the_reserved_characters_decode_too() {
    assert_eq!(decode_component("%3A%2F%3F%23%26%3D").unwrap(), ":/?#&=");
}

#[test]
fn text_that_is_not_escaped_is_kept_and_a_plus_is_not_a_space() {
    assert_eq!(decode_component("a+b c é").unwrap(), "a+b c é");
}

#[test]
fn a_multi_byte_run_decodes_to_one_character() {
    assert_eq!(decode_component("%C3%A9").unwrap(), "é");
    assert_eq!(decode_component("%F0%9F%98%80").unwrap(), "😀");
    assert_eq!(decode_component("x%C3%A9y%E2%82%ACz").unwrap(), "xéy€z");
}

/// The layout contract's bad input.
#[test]
fn a_truncated_sequence_is_malformed() {
    assert_eq!(decode_component("%E0%A4%A"), Err(InvalidEscape));
    assert_eq!(decode_component("%E0%A4"), Err(InvalidEscape));
    assert_eq!(decode_component("%C3"), Err(InvalidEscape));
}

#[test]
fn a_percent_without_two_hex_digits_is_malformed() {
    for text in ["%", "%1", "%G1", "%1G", "100%", "%%20", "%+1", "%-1", "%é"] {
        assert_eq!(decode_component(text), Err(InvalidEscape), "{text}");
    }
}

#[test]
fn a_sequence_cut_short_by_other_text_is_malformed() {
    assert_eq!(decode_component("%C3a"), Err(InvalidEscape));
    assert_eq!(decode_component("%E2%82x"), Err(InvalidEscape));
    assert_eq!(decode_component("%E2 %82%AC"), Err(InvalidEscape));
}

#[test]
fn a_continuation_byte_alone_is_malformed() {
    assert_eq!(decode_component("%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%BF"), Err(InvalidEscape));
}

#[test]
fn a_continuation_that_is_not_one_is_malformed() {
    assert_eq!(decode_component("%C3%28"), Err(InvalidEscape));
    assert_eq!(decode_component("%E2%82%2F"), Err(InvalidEscape));
}

#[test]
fn a_lead_of_five_bytes_or_more_is_malformed() {
    assert_eq!(decode_component("%F8%88%80%80%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%FF"), Err(InvalidEscape));
}

#[test]
fn an_overlong_sequence_is_malformed() {
    assert_eq!(decode_component("%C0%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%C1%BF"), Err(InvalidEscape));
    assert_eq!(decode_component("%E0%80%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%F0%80%80%80"), Err(InvalidEscape));
}

#[test]
fn a_surrogate_is_malformed() {
    assert_eq!(decode_component("%ED%A0%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%ED%BF%BF"), Err(InvalidEscape));
}

#[test]
fn a_code_point_past_the_last_is_malformed() {
    assert_eq!(decode_component("%F4%90%80%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%F5%80%80%80"), Err(InvalidEscape));
    assert_eq!(decode_component("%F4%8F%BF%BF").unwrap(), "\u{10ffff}");
}

#[test]
fn the_edges_of_each_length_decode() {
    assert_eq!(decode_component("%7F").unwrap(), "\u{7f}");
    assert_eq!(decode_component("%C2%80").unwrap(), "\u{80}");
    assert_eq!(decode_component("%DF%BF").unwrap(), "\u{7ff}");
    assert_eq!(decode_component("%E0%A0%80").unwrap(), "\u{800}");
    assert_eq!(decode_component("%EF%BF%BF").unwrap(), "\u{ffff}");
    assert_eq!(decode_component("%F0%90%80%80").unwrap(), "\u{10000}");
}

#[test]
fn what_is_encoded_decodes_back() {
    let text = "a b&c=d/é€😀 100% \"quoted\" (x) *y* !z~ 'w' \t\n";
    assert_eq!(decode_component(&encode_component(text)).unwrap(), text);
}

#[test]
fn the_error_says_what_javascript_says() {
    assert_eq!(InvalidEscape.to_string(), "URI malformed");
}
