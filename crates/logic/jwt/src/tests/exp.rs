//! What an `exp` says as JavaScript says it, and the numbers that come into it.

use super::*;
use crate::number::{js_number, round};

#[test]
fn an_exp_past_what_a_date_holds_reads_as_javascript_reads_it() {
    let at = |payload: &str| expiry_of_payload(payload, Some(NOW_MS)).unwrap().text;
    assert_eq!(
        at(r#"{"exp":1e999}"#),
        "Valid — expires in Infinityd (Invalid Date)"
    );
    assert_eq!(
        at(r#"{"exp":-1e999}"#),
        "Expired Infinityd ago (exp: Invalid Date)"
    );
    assert_eq!(
        at(r#"{"exp":1e300}"#),
        "Valid — expires in 1.1574074074074075e+295d (Invalid Date)"
    );
    // 8.64e12 seconds is the last second a `Date` holds, and one more is not.
    assert_eq!(
        at(r#"{"exp":8640000000000}"#).rsplit_once('(').unwrap().1,
        "ms 8640000000000000)"
    );
    assert!(at(r#"{"exp":8640000000001}"#).ends_with("(Invalid Date)"));
    assert!(at(r#"{"exp":-8640000000001}"#).ends_with("(exp: Invalid Date)"));
}

#[test]
fn an_exp_with_a_fraction_loses_it_in_the_date_and_not_in_the_wait() {
    let text = expiry_of_payload(r#"{"exp":1704067230.7}"#, Some(NOW_MS))
        .unwrap()
        .text;
    assert!(text.starts_with("Valid — expires in 31s"), "{text}");
    assert!(text.ends_with("(ms 1704067230700)"), "{text}");
}

#[test]
fn the_wait_is_in_the_largest_unit_it_fills() {
    let at = |seconds: i64| {
        expiry_of_payload(
            &format!("{{\"exp\":{}}}", 1_704_067_200 + seconds),
            Some(NOW_MS),
        )
        .unwrap()
        .text
    };
    assert!(at(59).contains("in 59s "));
    assert!(at(60).contains("in 1m "));
    assert!(at(3599).contains("in 60m "));
    assert!(at(3600).contains("in 1h "));
    assert!(at(86399).contains("in 24h "));
    assert!(at(86400).contains("in 1d "));
    assert!(at(129_600).contains("in 2d "));
    assert!(at(-59).contains("Expired 59s ago"));
    assert!(at(-86400).contains("Expired 1d ago"));
}

#[test]
fn no_clock_says_nothing_of_expiry() {
    assert_eq!(expiry_of_payload(r#"{"exp":1}"#, None), None);
}

#[test]
fn a_page_that_cannot_write_dates_says_so() {
    let text = decode(&token_of("{}", r#"{"exp":5}"#), Some(0), &|_| None)
        .unwrap()
        .expiry
        .unwrap()
        .text;
    assert_eq!(text, format!("Valid — expires in 5s ({NO_DATE})"));
}

#[test]
fn a_number_is_the_shortest_that_reads_back() {
    for (number, text) in [
        (0.0, "0"),
        (-0.0, "0"),
        (1.0, "1"),
        (-1.5, "-1.5"),
        (100.0, "100"),
        (1e21, "1e+21"),
        (1e20, "100000000000000000000"),
        (1.2345e-7, "1.2345e-7"),
        (0.000_001, "0.000001"),
        (123.456, "123.456"),
        (f64::MAX, "1.7976931348623157e+308"),
        (5e-324, "5e-324"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
        (f64::NAN, "NaN"),
        (0.1 + 0.2, "0.30000000000000004"),
        // Halfway between two shortest candidates: the even one, as JavaScript writes it.
        (1e14 + 0.125, "100000000000000.12"),
        (1e14 + 0.375, "100000000000000.38"),
        (1e14 + 0.625, "100000000000000.62"),
        (1e14 + 0.875, "100000000000000.88"),
        (562_949_953_421_312.5, "562949953421312.5"),
        (4_294_967_296.0, "4294967296"),
    ] {
        assert_eq!(js_number(number), text);
    }
}

#[test]
fn a_half_rounds_up_and_a_near_half_does_not() {
    for (number, rounded) in [
        (2.5, 3.0),
        (-2.5, -2.0),
        (0.5, 1.0),
        (-0.5, 0.0),
        (1.4, 1.0),
        (-1.6, -2.0),
        (0.499_999_999_999_999_94, 0.0),
        (4_503_599_627_370_497.0, 4_503_599_627_370_497.0),
    ] {
        assert_eq!(round(number), rounded, "{number}");
    }
}

#[test]
fn random_bytes_never_panic() {
    let mut seed = 7_u32;
    for _ in 0..300 {
        let mut bytes = Vec::new();
        for _ in 0..(seed % 50) {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            bytes.push(u8::try_from(seed >> 24).unwrap_or_default());
        }
        let token = format!("{}.{}.s", spell(&bytes), spell(&bytes));
        assert!(read(&token).is_err());
        seed = seed.wrapping_add(1);
    }
}
