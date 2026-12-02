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

/// The decimal number `text` starts with: digits, a point, digits, and an
/// exponent, of which the integer or the fraction digits must be there. Rust
/// reads what that holds and rounds as JavaScript does.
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
    let mut end = integer + if has_point { 1 + fraction } else { 0 };
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let power = digits(end + 1 + sign);
        // An `e` with no digit after it is not an exponent.
        if power > 0 {
            end += 1 + sign + power;
        }
    }
    text.get(..end)?.parse().ok()
}
