//! JavaScript's `parseFloat`: the number a string starts with.

use crate::is_js_whitespace;

/// What `parseFloat(text)` makes of `text`, `None` for `NaN`. It skips the
/// whitespace `trim` skips, takes an optional sign, then `Infinity` or a
/// decimal number (digits, a fraction, an exponent), and ignores whatever
/// follows. A `0x` prefix is not hexadecimal: `parseFloat("0x10")` is `0`.
pub(crate) fn parse_float(text: &str) -> Option<f64> {
    let text = text.trim_start_matches(is_js_whitespace);
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let magnitude = if unsigned.starts_with("Infinity") {
        f64::INFINITY
    } else {
        decimal(unsigned)?
    };
    Some(if negative { -magnitude } else { magnitude })
}

/// How many significant digits of a mantissa are kept: no more than 767 can
/// change which `f64` a decimal is nearest.
const KEPT_DIGITS: usize = 800;

/// The largest exponent that is kept: a mantissa of a few hundred digits is
/// past `f64`'s range, one way or the other, long before it.
const MOST_EXPONENT: i64 = 1_000_000;

/// The decimal number `text` starts with: digits, a point, digits, and an
/// exponent, of which the integer or the fraction digits must be there. The
/// mantissa and the exponent are read apart and joined as digits and one
/// power of ten, so a long mantissa and a long exponent that offset each other
/// (`1` and 700,000 zeros, `e-700000`) are the number they are; Rust then
/// reads that and rounds as JavaScript does.
fn decimal(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes
            .iter()
            .skip(from)
            .take_while(|byte| byte.is_ascii_digit())
            .count()
    };
    let integer = digits(0);
    let has_point = bytes.get(integer) == Some(&b'.');
    let fraction = if has_point { digits(integer + 1) } else { 0 };
    if integer == 0 && fraction == 0 {
        return None;
    }
    // "5." is 5 and ".5" is 0.5, but "." is no number.
    let end = integer + if has_point { 1 + fraction } else { 0 };
    let mut power = 0_i64;
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let negative = bytes.get(end + 1) == Some(&b'-');
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let from = end + 1 + sign;
        // An `e` with no digit after it is not an exponent.
        power = bytes
            .iter()
            .skip(from)
            .take_while(|byte| byte.is_ascii_digit())
            .fold(0_i64, |power, byte| {
                power
                    .saturating_mul(10)
                    .saturating_add(i64::from(byte - b'0'))
            });
        if negative {
            power = -power;
        }
    }
    let mantissa: String = text
        .get(..end)?
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    // The point moves past the fraction's digits.
    let fraction = i64::try_from(fraction).ok()?;
    scaled(&mantissa, power.saturating_sub(fraction))
}

/// The digits of `mantissa` times ten to the `power`: its leading and trailing
/// zeros are only a power of ten, and past [`KEPT_DIGITS`] digits only that
/// some are left matters.
fn scaled(mantissa: &str, power: i64) -> Option<f64> {
    let significant = mantissa.trim_start_matches('0');
    let trimmed = significant.trim_end_matches('0');
    if trimmed.is_empty() {
        return Some(0.0);
    }
    let zeros = i64::try_from(significant.len() - trimmed.len()).unwrap_or(i64::MAX);
    let mut power = power.saturating_add(zeros);
    let mut kept = trimmed.to_owned();
    if let Some((head, dropped)) = trimmed.split_at_checked(KEPT_DIGITS) {
        // The last digit is not a zero, so something nonzero was dropped: a
        // one stands for it, a digit below the rest.
        let dropped = i64::try_from(dropped.len()).unwrap_or(i64::MAX);
        power = power.saturating_add(dropped).saturating_sub(1);
        kept = format!("{head}1");
    }
    let power = power.clamp(-MOST_EXPONENT, MOST_EXPONENT);
    format!("{kept}e{power}").parse().ok()
}
