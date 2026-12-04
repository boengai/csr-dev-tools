//! What the port reads as JavaScript does, case by case, and what it bounds.

use super::*;

fn payload_of(json: &str) -> String {
    read(&token_of("{}", json)).unwrap().payload_json
}

#[test]
fn a_key_written_twice_is_one_property_in_the_place_of_the_first() {
    assert_eq!(
        payload_of(r#"{"a":1,"b":2,"a":3}"#),
        "{\n  \"a\": 3,\n  \"b\": 2\n}"
    );
}

#[test]
fn an_array_index_key_comes_before_the_others_lowest_first() {
    assert_eq!(
        payload_of(r#"{"b":0,"10":1,"a":2,"9":3,"01":4,"4294967294":5,"4294967295":6}"#),
        "{\n  \"9\": 3,\n  \"10\": 1,\n  \"4294967294\": 5,\n  \"b\": 0,\n  \"a\": 2,\n  \"01\": 4,\n  \"4294967295\": 6\n}"
    );
}

#[test]
fn a_number_is_written_as_javascript_writes_it() {
    assert_eq!(
        payload_of(
            r#"{"a":1E2,"b":-0,"c":0.1,"d":1e21,"e":1e-7,"f":123456789012345680000,"g":1.5e300,"h":0.000001}"#
        ),
        "{\n  \"a\": 100,\n  \"b\": 0,\n  \"c\": 0.1,\n  \"d\": 1e+21,\n  \"e\": 1e-7,\n  \"f\": 123456789012345680000,\n  \"g\": 1.5e+300,\n  \"h\": 0.000001\n}"
    );
}

#[test]
fn a_number_past_a_double_is_null_as_json_stringify_writes_it() {
    assert_eq!(
        payload_of(r#"{"a":1e999,"b":-1e999}"#),
        "{\n  \"a\": null,\n  \"b\": null\n}"
    );
}

#[test]
fn a_string_is_quoted_as_json_stringify_quotes_it() {
    assert_eq!(
        payload_of(r#"{"a":"\u0001\u001f\b\f\n\r\t\"\\\/\u007f\u2028é"}"#),
        "{\n  \"a\": \"\\u0001\\u001f\\b\\f\\n\\r\\t\\\"\\\\/\u{7f}\u{2028}é\"\n}"
    );
}

#[test]
fn a_surrogate_pair_is_one_character_and_a_lone_one_is_escaped() {
    assert_eq!(
        payload_of(
            r#"{"pair":"\ud83d\ude00","high":"\ud800","low":"\udc00x","swapped":"\ude00\ud83d"}"#
        ),
        "{\n  \"pair\": \"😀\",\n  \"high\": \"\\ud800\",\n  \"low\": \"\\udc00x\",\n  \"swapped\": \"\\ude00\\ud83d\"\n}"
    );
}

#[test]
fn whitespace_between_tokens_is_read_and_formatted_away() {
    assert_eq!(
        payload_of(" {\t\"a\" :\n[ 1 ,\r2 , { } , [ ] ] } "),
        "{\n  \"a\": [\n    1,\n    2,\n    {},\n    []\n  ]\n}"
    );
}

#[test]
fn a_byte_order_mark_is_dropped_as_the_text_decoder_drops_it() {
    let header = spell(b"{}");
    let payload = spell(b"\xef\xbb\xbf{\"a\":1}");
    assert_eq!(
        read(&format!("{header}.{payload}.s")).unwrap().payload_json,
        "{\n  \"a\": 1\n}"
    );
}

#[test]
fn json_that_javascript_refuses_is_refused() {
    for bad in [
        "{",
        "{\"a\":1,}",
        "{'a':1}",
        "{\"a\":01}",
        "{\"a\":+1}",
        "{\"a\":.5}",
        "{\"a\":1.}",
        "{\"a\":NaN}",
        "{\"a\":Infinity}",
        "{\"a\":\"\u{1}\"}",
        "{\"a\":\"\\x41\"}",
        "{\"a\":\"\\u12\"}",
        "{\"a\":1} x",
        "{\"a\":1}{}",
        "{a:1}",
        "{\"a\" 1}",
        "[1,]",
        "{\"a\":tru}",
        "{\"a\":-}",
        "// c\n{}",
        "{\"a\":\u{a0}1}",
        "\u{feff}\u{feff}{}",
    ] {
        assert_eq!(read(&token_of("{}", bad)), Err(Error::Segments), "{bad:?}");
    }
}

#[test]
fn a_header_and_a_payload_that_are_not_objects_are_refused() {
    for other in ["[]", "42", "\"x\"", "null", "true", "[{}]"] {
        assert_eq!(
            read(&token_of(other, "{}")),
            Err(Error::Segments),
            "{other}"
        );
        assert_eq!(
            read(&token_of("{}", other)),
            Err(Error::Segments),
            "{other}"
        );
    }
}

#[test]
fn a_segment_one_character_past_a_group_is_refused() {
    assert_eq!(read("e.e30.s"), Err(Error::Segments));
    assert_eq!(read("e30.e.s"), Err(Error::Segments));
    assert!(read("e30.e30.s").is_ok());
}

#[test]
fn a_segment_whose_length_leaves_one_character_over_is_refused_though_its_bytes_are_json() {
    // `{"a":100}` is nine bytes: twelve characters, and one more is not a
    // length `atob` takes, however it ends.
    let json = spell(b"{\"a\":100}");
    assert_eq!(json.len(), 12);
    assert!(read(&format!("e30.{json}.s")).is_ok());
    for extra in ["A", "AAAAA", "_"] {
        assert_eq!(
            read(&format!("e30.{json}{extra}.s")),
            Err(Error::Segments),
            "{extra}"
        );
        assert_eq!(
            read(&format!("{json}{extra}.e30.s")),
            Err(Error::Segments),
            "{extra}"
        );
    }
    // Two and three characters over are lengths `atob` takes: a space, and two.
    assert!(read(&format!("e30.{json}IA.s")).is_ok());
    assert!(read(&format!("e30.{json}ICA.s")).is_ok());
}

#[test]
fn leftover_bits_are_dropped_as_atob_drops_them() {
    // "e30" and "e31" both end in bits that are not part of a byte.
    assert_eq!(read("e31.e30.s").unwrap().header, "{}");
}

#[test]
fn json_nested_past_the_bound_is_refused_and_at_it_is_read() {
    let nested = |depth: usize| format!("{}{}", "[".repeat(depth - 1), "]".repeat(depth - 1));
    let at = format!("{{\"a\":{}}}", nested(MAX_DEPTH));
    assert!(read(&token_of("{}", &at)).is_ok());
    let past = format!("{{\"a\":{}}}", nested(MAX_DEPTH + 1));
    assert_eq!(read(&token_of("{}", &past)), Err(Error::Segments));
    let objects = format!(
        "{}{}",
        "{\"a\":".repeat(MAX_DEPTH + 1),
        "{}".to_owned() + &"}".repeat(MAX_DEPTH + 1)
    );
    assert_eq!(read(&token_of("{}", &objects)), Err(Error::Segments));
}

#[test]
fn a_hostile_depth_does_not_overflow_the_stack() {
    let deep = "[".repeat(200_000);
    assert_eq!(read(&token_of("{}", &deep)), Err(Error::Segments));
    let deep = "{\"a\":".repeat(200_000);
    assert_eq!(read(&token_of("{}", &deep)), Err(Error::Segments));
}

#[test]
fn a_token_past_the_size_bound_is_refused_after_its_shape() {
    let long = format!("{}.{}.s", "a".repeat(MAX_TOKEN_BYTES), "b");
    assert_eq!(read(&long), Err(Error::Segments));
    let ill = format!("{}!.b.s", "a".repeat(MAX_TOKEN_BYTES));
    assert_eq!(read(&ill), Err(Error::Shape));
    let just = format!("e30.e30.{}", "s".repeat(MAX_TOKEN_BYTES - 8));
    assert_eq!(just.len(), MAX_TOKEN_BYTES);
    assert!(read(&just).is_ok());
}

#[test]
fn many_keys_are_read_in_one_pass() {
    let body: Vec<String> = (0..50_000)
        .map(|key| format!("\"k{}\":{key}", key % 40_000))
        .collect();
    let payload = format!("{{{}}}", body.join(","));
    let decoded = read(&token_of("{}", &payload)).unwrap();
    assert!(decoded.payload_json.contains("\"k0\": 40000"));
}

/// `{"a":"…"}` written is eleven bytes and the string when the closing line is
/// asked for, so a limit is met or passed by the length of the string.
#[test]
fn the_output_limit_is_met_and_refused_one_byte_past() {
    let object = |text: &str| match json::parse(&format!("{{\"a\":\"{text}\"}}")) {
        Some(json::Value::Object(object)) => object,
        _ => panic!("not an object"),
    };
    let limit = 40;
    let at = "x".repeat(limit - 11);
    let past = "x".repeat(limit - 10);
    assert_eq!(
        stringify::stringify(&object(&at), limit),
        Some(format!("{{\n  \"a\": \"{at}\"\n}}"))
    );
    assert_eq!(stringify::stringify(&object(&past), limit), None);
}

#[test]
fn a_wide_array_at_the_depth_limit_is_refused_and_not_written() {
    let open = "[".repeat(MAX_DEPTH - 1);
    let wide = format!(
        "{{\"a\":{open}{}0{}}}",
        "0,".repeat(200_000),
        "]".repeat(MAX_DEPTH - 1)
    );
    let token = token_of("{}", &wide);
    assert!(
        token.len() < MAX_TOKEN_BYTES,
        "the token is past its own bound"
    );
    assert_eq!(read(&token), Err(Error::Segments));
    // The same elements, a few levels in, are written.
    let shallow = format!("{{\"a\":[{}0]}}", "0,".repeat(20_000));
    assert!(read(&token_of("{}", &shallow)).is_ok());
}

#[test]
fn a_number_past_the_length_bound_is_refused_and_not_read_wrong() {
    // `1.` and zeros and `1`: the number one, written in `length` characters.
    let one = |length: usize| format!("{{\"a\":1.{}1}}", "0".repeat(length - 3));
    assert_eq!(payload_of(&one(json::MAX_NUMBER_CHARS)), "{\n  \"a\": 1\n}");
    assert_eq!(
        read(&token_of("{}", &one(json::MAX_NUMBER_CHARS + 1))),
        Err(Error::Segments)
    );
    // Digits that offset a large exponent: JavaScript reads this as 10000, and
    // Rust's parser as 0.
    let offset = format!("{{\"exp\":0.{}1e700005}}", "0".repeat(700_000));
    assert_eq!(read(&token_of("{}", &offset)), Err(Error::Segments));
    // The same number short is read as JavaScript reads it.
    assert_eq!(payload_of(r#"{"a":0.0001e8}"#), "{\n  \"a\": 10000\n}");
}
