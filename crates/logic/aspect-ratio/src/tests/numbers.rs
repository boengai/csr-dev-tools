use super::*;

#[test]
fn a_blank_text_is_zero_and_a_sign_is_read() {
    assert_eq!(to_number(""), 0.0);
    assert_eq!(to_number(" \u{a0}\n"), 0.0);
    assert_eq!(to_number("+5"), 5.0);
    assert_eq!(to_number("-5.5e1"), -55.0);
    assert_eq!(to_number("-Infinity"), f64::NEG_INFINITY);
}

#[test]
fn what_is_not_a_decimal_literal_is_nan() {
    for text in [
        ".", "1e", "e1", "1e+", "1_0", "inf", "infinity", "NaN", "Infinit", "1 0", "--1", "+-1",
        "1.2.3", "0x", "0xg", "-0x10", "0b2", "0o8", "١٢",
    ] {
        assert!(to_number(text).is_nan(), "{text:?}");
    }
}

#[test]
fn prefixed_integers_are_read_in_their_radix() {
    assert_eq!(to_number("0xff"), 255.0);
    assert_eq!(to_number("0XFF"), 255.0);
    assert_eq!(to_number("0o17"), 15.0);
    assert_eq!(to_number("0b101"), 5.0);
}

/// What `Number` gave, in Node 24, for integers past what a float keeps.
#[test]
fn a_long_prefixed_integer_is_the_float_nearest_it() {
    let one_then_zeros = format!("0x1{}", "0".repeat(40));
    assert_eq!(
        to_js_string(to_number(&one_then_zeros)),
        "1.461501637330903e+48"
    );
    // 2^53 + 1 is halfway between two floats and goes to the even one; 2^53 + 3 does too.
    assert_eq!(
        to_js_string(to_number("0x20000000000001")),
        "9007199254740992"
    );
    assert_eq!(
        to_js_string(to_number("0x20000000000003")),
        "9007199254740996"
    );
    // A one far below the half breaks the tie upward.
    let above_half = format!("0x20000000000001{}1", "0".repeat(30));
    assert_eq!(
        to_js_string(to_number(&above_half)),
        "1.9156194260823615e+53"
    );
    assert_eq!(to_number(&format!("0x{}", "f".repeat(256))), f64::INFINITY);
    assert_eq!(to_number("0x0000"), 0.0);
    assert_eq!(
        to_number(&format!("0b{}", "1".repeat(54))),
        18_014_398_509_481_984.0
    );
}

#[test]
fn rounding_takes_a_half_up() {
    assert_eq!(round(2.5), 3.0);
    assert_eq!(round(-2.5), -2.0);
    assert_eq!(round(2.4), 2.0);
    assert_eq!(round(0.499_999_999_999_999_94), 0.0);
}

#[test]
fn a_number_is_written_as_to_string_writes_it() {
    assert_eq!(to_js_string(0.0), "0");
    assert_eq!(to_js_string(-0.0), "0");
    assert_eq!(to_js_string(1080.0), "1080");
    assert_eq!(to_js_string(-3.0), "-3");
    assert_eq!(to_js_string(0.5), "0.5");
    assert_eq!(to_js_string(1e20), "100000000000000000000");
    assert_eq!(to_js_string(1e21), "1e+21");
    assert_eq!(to_js_string(1.5e300), "1.5e+300");
    assert_eq!(to_js_string(1e-7), "1e-7");
    assert_eq!(to_js_string(f64::NAN), "NaN");
    assert_eq!(to_js_string(f64::INFINITY), "Infinity");
    assert_eq!(to_js_string(f64::NEG_INFINITY), "-Infinity");
}

/// Each of these is halfway between two texts as long as it, both of which read
/// back as it. Rust's text for it ends on the odd digit, and what Node 24
/// wrote ends on the even one.
#[test]
fn a_tie_between_two_shortest_texts_is_written_with_the_even_last_digit() {
    let eighths = 8_589_934_592.0;
    assert_eq!(to_js_string(eighths + 1.0 / 128.0), "8589934592.007812");
    assert_eq!(to_js_string(-eighths - 1.0 / 128.0), "-8589934592.007812");
    assert_eq!(to_js_string(eighths + 5.0 / 128.0), "8589934592.039062");
    assert_eq!(to_js_string(eighths + 9.0 / 128.0), "8589934592.070312");
    // The text of a small number is in the exponent form, and the tie is in its places too.
    assert_eq!(to_js_string(5.0 / 8_388_608.0), "5.960464477539062e-7");
    assert_eq!(to_js_string(2.0_f64.powi(-25)), "2.9802322387695312e-8");
    // The same number, said as either text.
    assert_eq!(
        to_js_string(to_number("8589934592.007813")),
        "8589934592.007812"
    );
}

/// A tie whose even text is the one Rust gives is left as it is.
#[test]
fn a_tie_that_rust_already_writes_with_the_even_digit_is_left_alone() {
    let eighths = 8_589_934_592.0;
    assert_eq!(to_js_string(eighths + 3.0 / 128.0), "8589934592.023438");
    assert_eq!(to_js_string(eighths + 7.0 / 128.0), "8589934592.054688");
}

/// A number nearer one text than the other, an odd digit included, is written
/// with the nearer one, and so is a power of two, whose lower neighbour is
/// closer than its upper and which the even text does not read back as.
#[test]
fn a_number_that_is_no_tie_keeps_the_nearer_text() {
    assert_eq!(to_js_string(0.1), "0.1");
    assert_eq!(to_js_string(0.3), "0.3");
    assert_eq!(to_js_string(1.7), "1.7");
    assert_eq!(to_js_string(8_589_934_592.007_814), "8589934592.007814");
    assert_eq!(to_js_string(2.0_f64.powi(-24)), "5.960464477539063e-8");
    assert_eq!(to_js_string(-(2.0_f64.powi(-24))), "-5.960464477539063e-8");
}

#[test]
fn blank_is_what_trim_leaves_empty() {
    assert!(is_blank(""));
    assert!(is_blank(" \t\u{feff}\u{2028}"));
    assert!(!is_blank("\u{85}"));
    assert!(!is_blank(" 0 "));
}
