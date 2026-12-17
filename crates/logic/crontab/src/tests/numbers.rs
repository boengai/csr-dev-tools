//! The numbers as JavaScript writes and reads them, and the shape the choices
//! are saved in.

use crate::number::{is_number, js_text, parse_int};
use crate::{Config, Field, Mode};

#[test]
fn a_number_is_written_as_string_writes_it() {
    assert_eq!(js_text(5.0), "5");
    assert_eq!(js_text(-5.0), "-5");
    assert_eq!(js_text(1.5), "1.5");
    assert_eq!(js_text(0.0), "0");
    assert_eq!(js_text(-0.0), "0");
    assert_eq!(js_text(0.1 + 0.2), "0.30000000000000004");
    assert_eq!(js_text(1e20), "100000000000000000000");
    assert_eq!(js_text(1e21), "1e+21");
    assert_eq!(js_text(-1.5e25), "-1.5e+25");
    assert_eq!(js_text(0.000_001), "0.000001");
    assert_eq!(js_text(1e-7), "1e-7");
    assert_eq!(js_text(f64::NAN), "NaN");
    assert_eq!(js_text(f64::INFINITY), "Infinity");
    assert_eq!(js_text(f64::NEG_INFINITY), "-Infinity");
}

#[test]
fn parse_int_reads_the_whole_number_a_text_starts_with() {
    assert_eq!(parse_int("42"), Some(42.0));
    assert_eq!(parse_int("  -7x"), Some(-7.0));
    assert_eq!(parse_int("+3"), Some(3.0));
    assert_eq!(parse_int("5.9"), Some(5.0));
    assert_eq!(parse_int("1e3"), Some(1.0));
    assert_eq!(parse_int("0x10"), Some(0.0));
    assert_eq!(parse_int("007"), Some(7.0));
}

#[test]
fn parse_int_reads_nothing_where_there_is_no_digit() {
    for text in ["", " ", "x5", "-", "+", "- 5", "--5", "٣", ".5"] {
        assert_eq!(parse_int(text), None, "{text:?}");
    }
}

/// Zero has no sign, as the corpus's `Object.is` check holds.
#[test]
fn parse_int_has_no_negative_zero() {
    assert!(parse_int("-0").is_some_and(f64::is_sign_positive));
}

#[test]
fn parse_int_of_a_huge_number_is_a_float() {
    assert_eq!(parse_int(&"9".repeat(400)), Some(f64::INFINITY));
}

/// What `TextInput` hands on for a number box: whatever `Number` takes.
#[test]
fn a_number_box_takes_what_number_takes() {
    for text in [
        "",
        " ",
        "5",
        "-5",
        "1.5",
        ".5",
        "5.",
        "1e3",
        " 7 ",
        "Infinity",
        "-Infinity",
        "0x1f",
        "0XFF",
        "0b101",
        "0o17",
    ] {
        assert!(is_number(text), "{text:?}");
    }
    for text in [
        "abc", "nan", "inf", "infinity", "5abc", "-", "1 2", "0x", "0b", "0o", "0xg", "0b2",
        "-0x10",
    ] {
        assert!(!is_number(text), "{text:?}");
    }
}

/// The persistence golden: the saved current value, whose order of parts is
/// the golden's.
#[test]
fn what_main_saved_is_read_back() {
    let saved = r#"{"dayOfMonth":{"mode":"every"},"dayOfWeek":{"mode":"every"},"hour":{"mode":"interval","interval":1},"minute":{"mode":"interval","interval":5},"month":{"mode":"every"}}"#;
    let config: Config = serde_json::from_str(saved).unwrap();
    assert_eq!(config.minute.mode, Mode::Interval);
    assert_eq!(config.minute.interval, Some(5.0));
    assert_eq!(config.expression(), "*/5 */1 * * *");
    // `serde_json` writes a whole number as `5.0`; the shell's save writes it
    // as JavaScript does (`persist`'s own tests hold that).
    assert_eq!(
        serde_json::to_string(&config).unwrap().replace(".0", ""),
        saved
    );
}

/// What is not chosen is not written, and a part keeps the order the golden's
/// shape gives it.
#[test]
fn the_parts_are_saved_in_the_goldens_order() {
    let all = Field {
        mode: Mode::Range,
        interval: Some(2.0),
        values: Some(vec![1.0]),
        range_start: Some(3.0),
        range_end: Some(4.0),
    };
    assert_eq!(
        serde_json::to_string(&all).unwrap(),
        r#"{"mode":"range","interval":2.0,"values":[1.0],"rangeStart":3.0,"rangeEnd":4.0}"#
    );
    assert_eq!(
        serde_json::to_string(&Field::default()).unwrap(),
        r#"{"mode":"every"}"#
    );
}

#[test]
fn the_default_is_every_field_on_every() {
    let saved = serde_json::to_string(&Config::default()).unwrap();
    assert_eq!(
        saved,
        r#"{"dayOfMonth":{"mode":"every"},"dayOfWeek":{"mode":"every"},"hour":{"mode":"every"},"minute":{"mode":"every"},"month":{"mode":"every"}}"#
    );
}

/// A mode that is none of the four does not decode, so a saved one takes its
/// default (ADR-0032 decision 4) and nothing is rejected.
#[test]
fn a_mode_that_is_none_of_the_four_is_not_a_choice() {
    assert!(serde_json::from_str::<Field>(r#"{"mode":"sometimes"}"#).is_err());
    assert!(serde_json::from_str::<Field>(r#"{"mode":"specific","values":"mondays"}"#).is_err());
}
