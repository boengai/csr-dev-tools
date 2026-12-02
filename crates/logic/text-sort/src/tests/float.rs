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
