//! A number as JavaScript writes it (`Number::toString`), and `Math.round`.

/// `String(value)`: the shortest digits that read back as `value`, in decimal
/// up to 21 digits and from 1e-6, and in exponent form beyond.
pub(crate) fn js_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}Infinity");
    }
    let scientific = shortest(value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(|digit| *digit != '.').collect();
    let exponent: i64 = exponent.parse().unwrap_or_default();
    format!("{sign}{}", place(&digits, exponent))
}

/// The shortest digits that read back as `value`, as `d.ddde-n`. Where `value`
/// lies halfway between two such candidates (`100000000000000.125`),
/// JavaScript takes the one with the even last digit and Rust the upper one, so
/// the digits are rounded again, exactly and to even, to the same length, and
/// kept when they read back as `value`.
fn shortest(value: f64) -> String {
    let shortest = format!("{value:e}");
    let places = shortest.split_once('e').map_or(0, |(mantissa, _)| {
        mantissa
            .chars()
            .filter(char::is_ascii_digit)
            .count()
            .saturating_sub(1)
    });
    let even = format!("{value:.places$e}");
    if even.parse::<f64>().ok() == Some(value) {
        even
    } else {
        shortest
    }
}

/// The digits with their point placed, for a value of `digits` × 10^(`exponent`
/// − digits + 1): the steps of the specification, by `n = exponent + 1`.
fn place(digits: &str, exponent: i64) -> String {
    let count = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let n = exponent + 1;
    if count <= n && n <= 21 {
        let zeros = usize::try_from(n - count).unwrap_or_default();
        return format!("{digits}{}", "0".repeat(zeros));
    }
    if 0 < n && n <= 21 {
        let (whole, fraction) = digits.split_at(usize::try_from(n).unwrap_or_default());
        return format!("{whole}.{fraction}");
    }
    if -6 < n && n <= 0 {
        let zeros = usize::try_from(-n).unwrap_or_default();
        return format!("0.{}{digits}", "0".repeat(zeros));
    }
    let sign = if exponent.is_negative() { '-' } else { '+' };
    let power = exponent.unsigned_abs();
    match digits.split_at(1) {
        (first, "") => format!("{first}e{sign}{power}"),
        (first, rest) => format!("{first}.{rest}e{sign}{power}"),
    }
}

/// `Math.round`: the nearest whole number, a half going up (`-2.5` is `-2`).
pub(crate) fn round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}
