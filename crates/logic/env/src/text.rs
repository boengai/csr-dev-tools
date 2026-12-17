//! JavaScript's reading and writing of text and numbers, which `main`'s
//! conversions depend on.

/// What `\s` and `String.prototype.trim` take: Rust's `White_Space` without
/// U+0085, and with U+FEFF.
pub(crate) fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `text.trim()`.
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// `text.trimStart()`.
pub(crate) fn trim_start(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

/// `String(value)` of a finite number: the shortest digits that read back as
/// it, with no exponent from 1e-6 up to 1e21, and no sign on zero.
pub(crate) fn number_text(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let (digits, point) = shortest(value.abs());
    format!("{sign}{}", laid_out(&digits, point))
}

/// The fewest digits that read back as a positive, finite `value`, and where
/// the decimal point falls, counted from the first digit. They are
/// `serde_json`'s, which breaks a tie between two shortest texts to the even
/// last digit as JavaScript does, where Rust's own `{}` rounds it up.
fn shortest(value: f64) -> (String, i32) {
    let written = serde_json::Number::from_f64(value).map(|number| number.to_string());
    let written = written.unwrap_or_default();
    let (mantissa, power) = written.split_once('e').unwrap_or((&written, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits = format!("{whole}{fraction}");
    // Zeros before the first digit are no digits, and move the point with them.
    let zeros = digits.len() - digits.trim_start_matches('0').len();
    digits.drain(..zeros);
    digits.truncate(digits.trim_end_matches('0').len());
    // A text is never long enough for these lengths to saturate.
    let length = |text: &str| i32::try_from(text.len()).unwrap_or(i32::MAX);
    let point =
        length(whole) - i32::try_from(zeros).unwrap_or(i32::MAX) + power.parse().unwrap_or(0);
    (digits, point)
}

fn laid_out(digits: &str, point: i32) -> String {
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    if (count..=21).contains(&point) {
        let zeros = usize::try_from(point - count).unwrap_or_default();
        return format!("{digits}{}", "0".repeat(zeros));
    }
    if (1..=21).contains(&point) {
        let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or_default());
        return format!("{whole}.{fraction}");
    }
    if (-5..=0).contains(&point) {
        let zeros = usize::try_from(-point).unwrap_or_default();
        return format!("0.{}{digits}", "0".repeat(zeros));
    }
    let (first, rest) = digits.split_at(1);
    let dot = if rest.is_empty() { "" } else { "." };
    format!("{first}{dot}{rest}e{:+}", point - 1)
}
