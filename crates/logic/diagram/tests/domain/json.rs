//! Text as `JSON.parse` reads it (ADR-0032 decision 4), and how a position is
//! written.

use logic_diagram::{Position, parse_text, replace_lone_surrogates};
use serde_json::{Value, json};

#[test]
fn a_whole_number_up_to_two_to_the_53_is_written_without_a_fraction() {
    let at = |x: f64| serde_json::to_value(Position { x, y: 0.5 }).unwrap();
    assert_eq!(
        at(9_007_199_254_740_992.0),
        json!({ "x": 9_007_199_254_740_992_i64, "y": 0.5 })
    );
    assert_eq!(at(-3.0).to_string(), r#"{"x":-3,"y":0.5}"#);
}

fn read(text: &str) -> String {
    replace_lone_surrogates(text).into_owned()
}

#[test]
fn an_escape_that_is_no_surrogate_stays() {
    assert_eq!(read(r"a\u0041\n\u00e9b"), r"a\u0041\n\u00e9b");
    assert_eq!(read(r"é\u12 \uzzzz"), r"é\u12 \uzzzz");
}

#[test]
fn a_lone_half_is_replaced_and_a_pair_stays() {
    assert_eq!(read(r"x\ud83dy"), r"x\ufffdy");
    assert_eq!(read(r"x\ude00y"), r"x\ufffdy");
    assert_eq!(read(r"é\ud83d"), r"é\ufffd");
    assert_eq!(read(r"ab\ud83d\ude00z"), r"ab\ud83d\ude00z");
    assert_eq!(read(r"\ud83d\ude00\ud800!"), r"\ud83d\ude00\ufffd!");
    assert_eq!(read(r"\ud83d\ud83d"), r"\ufffd\ufffd");
    assert_eq!(read(r"\ud83d!\ude00"), r"\ufffd!\ufffd");
}

#[test]
fn an_escaped_backslash_is_not_the_start_of_an_escape() {
    assert_eq!(read(r"abc\\ud83d"), r"abc\\ud83d");
    assert_eq!(read(r"abc\\\ud83dz"), r"abc\\\ufffdz");
    assert_eq!(read(r"\\\ude00"), r"\\\ufffd");
}

#[test]
fn text_is_read_with_its_lone_halves_replaced_and_its_errors_named() {
    let read: Value = parse_text(r#"{"name":"half \ud83d emoji"}"#).unwrap();
    assert_eq!(read, json!({ "name": "half \u{fffd} emoji" }));
    let error = parse_text::<Value>("{").unwrap_err();
    assert!(error.contains("EOF"), "{error}");
}
