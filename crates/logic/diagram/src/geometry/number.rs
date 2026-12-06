//! A number as JavaScript writes it, for the edge path, and the few things
//! JavaScript does to numbers that Rust does not.

use std::cmp::Ordering;

/// `Number#toString()`: the shortest digits that read back as `value`, as a
/// plain decimal from 1e-6 up to (not including) 1e21 and with an exponent
/// beyond. Negative zero is `0`.
pub fn js_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if equal(value, 0.0) {
        return "0".to_owned();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_owned();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = exponent.parse::<i32>().unwrap_or(0) + 1;
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    let body = if count <= point && point <= 21 {
        let zeros = usize::try_from(point - count).unwrap_or(0);
        format!("{digits}{}", "0".repeat(zeros))
    } else if 0 < point && point <= 21 {
        let at = usize::try_from(point).unwrap_or(0);
        format!(
            "{}.{}",
            digits.get(..at).unwrap_or(""),
            digits.get(at..).unwrap_or("")
        )
    } else if -6 < point && point <= 0 {
        let zeros = usize::try_from(-point).unwrap_or(0);
        format!("0.{}{digits}", "0".repeat(zeros))
    } else {
        let power = point - 1;
        let signed = if power.is_negative() {
            format!("-{}", -power)
        } else {
            format!("+{power}")
        };
        match digits.split_at_checked(1) {
            Some((first, "")) => format!("{first}e{signed}"),
            Some((first, rest)) => format!("{first}.{rest}e{signed}"),
            None => digits,
        }
    };
    format!("{sign}{body}")
}

/// `Math.max` of two numbers: `NaN` if either is.
pub(super) fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        a
    } else if b.is_nan() {
        b
    } else {
        a.max(b)
    }
}

/// `Math.min` of two numbers: `NaN` if either is.
pub(super) fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        a
    } else if b.is_nan() {
        b
    } else {
        a.min(b)
    }
}

/// xyflow's `clamp(val, min, max)`: `Math.min(Math.max(val, min), max)`. It
/// does not panic where `min` is above `max`, as `f64::clamp` does.
pub(super) fn clamp(value: f64, low: f64, high: f64) -> f64 {
    min(max(value, low), high)
}

/// `a === b` of two numbers: `NaN` is equal to nothing, and `-0` to `0`.
pub(super) fn equal(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}
