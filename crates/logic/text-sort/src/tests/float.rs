//! JavaScript's `parseFloat`, as `float.rs` reads it.

use crate::float::parse_float;

/// What `parseFloat` returned for each in Node 24.5.0, `NaN` as `None`.
#[test]
fn it_reads_the_number_a_string_starts_with() {
    let cases: &[(&str, Option<f64>)] = &[
        ("", None),
        (" ", None),
        ("abc", None),
        ("1", Some(1.0)),
        ("-1", Some(-1.0)),
        ("+1", Some(1.0)),
        ("--1", None),
        ("+-1", None),
        ("- 1", None),
        ("  \n\t 7", Some(7.0)),
        ("\u{feff}\u{a0}\u{3000}7", Some(7.0)),
        ("\u{85}7", None),
        ("1.5", Some(1.5)),
        ("1.", Some(1.0)),
        (".5", Some(0.5)),
        ("-.5", Some(-0.5)),
        (".", None),
        ("-.", None),
        ("..5", None),
        ("1.5.5", Some(1.5)),
        ("1e3", Some(1000.0)),
        ("1E3", Some(1000.0)),
        ("1e+3", Some(1000.0)),
        ("1e-3", Some(0.001)),
        ("1.5e2", Some(150.0)),
        (".5e1", Some(5.0)),
        ("1e", Some(1.0)),
        ("1e+", Some(1.0)),
        ("1e-x", Some(1.0)),
        ("1ex", Some(1.0)),
        ("1e3.5", Some(1000.0)),
        ("1.e3", Some(1000.0)),
        ("0x10", Some(0.0)),
        ("0b11", Some(0.0)),
        ("1_000", Some(1.0)),
        ("1,5", Some(1.0)),
        ("12abc", Some(12.0)),
        ("007", Some(7.0)),
        ("٣", None),
        ("1e999", Some(f64::INFINITY)),
        ("-1e999", Some(f64::NEG_INFINITY)),
        ("1e-999", Some(0.0)),
        ("Infinity", Some(f64::INFINITY)),
        ("+Infinity", Some(f64::INFINITY)),
        ("-Infinity", Some(f64::NEG_INFINITY)),
        ("Infinityx", Some(f64::INFINITY)),
        ("infinity", None),
        ("Inf", None),
        ("NaN", None),
        ("inf", None),
        ("9007199254740993", Some(9_007_199_254_740_992.0)),
        ("0.1", Some(0.1)),
        ("5e-324", Some(5e-324)),
    ];
    for (text, want) in cases {
        let got = parse_float(text);
        assert_eq!(got, *want, "{text:?}");
    }
}

#[test]
fn minus_zero_is_zero_that_keeps_its_sign() {
    let got = parse_float("-0").unwrap();
    assert!(got == 0.0 && got.is_sign_negative());
    let got = parse_float("0").unwrap();
    assert!(got == 0.0 && got.is_sign_positive());
}

/// A mantissa and an exponent that offset each other are the number they make,
/// however long: each is read for its own length, not by a count of digits.
/// What `parseFloat` returned for each in Node 24.5.0.
#[test]
fn a_long_mantissa_and_a_long_exponent_offset_each_other() {
    let zeros = |count: usize| "0".repeat(count);
    let cases = [
        (format!("1{}e-700000", zeros(700_000)), 1.0),
        (format!("0.{}1e700001", zeros(700_000)), 1.0),
        (format!("1{}e-400", zeros(400)), 1.0),
        (format!("1{}e-310", zeros(310)), 1.0),
        (format!("123456789{}e-509", zeros(500)), 0.123_456_789),
        (format!("1{}e-899", "7".repeat(900)), 17.777_777_777_777_78),
        (format!("{}e-900", "9".repeat(900)), 1.0),
        (format!("0.{}e1", "9".repeat(900)), 10.0),
        ("0.000001e5".to_owned(), 0.1),
        ("1e400".to_owned(), f64::INFINITY),
        ("1e99999999999999999999".to_owned(), f64::INFINITY),
        ("1e-99999999999999999999".to_owned(), 0.0),
        ("0e99999999999".to_owned(), 0.0),
        (".0000e5".to_owned(), 0.0),
        ("2.4703282292062327e-324".to_owned(), 0.0),
        ("2.4703282292062328e-324".to_owned(), 5e-324),
    ];
    for (text, want) in cases {
        assert_eq!(parse_float(&text), Some(want), "{:.20}", text);
    }
}

/// How many digits of a mantissa decide the number: 800 are kept, and what
/// follows only has to show that something does.
#[test]
fn digits_past_the_kept_ones_only_show_that_there_are_more() {
    // Exactly halfway between two doubles, 2^53 + 1, with a digit far beyond:
    // the digit makes it larger, so it rounds up.
    let halfway = "9007199254740993";
    let above = format!("{halfway}{}1e-901", "0".repeat(900));
    assert_eq!(parse_float(&above), Some(9_007_199_254_740_994.0));
    let exact = format!("{halfway}{}e-900", "0".repeat(900));
    assert_eq!(parse_float(&exact), Some(9_007_199_254_740_992.0));
}
