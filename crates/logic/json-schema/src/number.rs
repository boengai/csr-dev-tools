//! A number as JavaScript writes it, `Number::toString` (ECMA-262 6.1.6.1.20).

/// `JSON.stringify`'s text for a number: `String(value)`, or `null` for one
/// that is not finite.
pub(crate) fn js_number(value: f64) -> String {
    if !value.is_finite() {
        return "null".to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let (digits, exponent) = digits_of(value.abs());
    let sign = if value.is_sign_negative() { "-" } else { "" };
    format!("{sign}{}", laid_out(&digits, exponent))
}

/// The shortest digits that read back as `value`, and the power of ten of the
/// first. Rust and JavaScript agree on the shortest, except that for a value
/// halfway between two of equal length JavaScript takes the one that is even
/// at its last digit and Rust the upper: the digits are rounded again,
/// exactly, to the same length, and kept when they read back as `value`.
fn digits_of(value: f64) -> (String, i32) {
    let shortest = format!("{value:e}");
    let (mantissa, _) = shortest.split_once('e').unwrap_or((&shortest, "0"));
    let places = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .count()
        .saturating_sub(1);
    let even = format!("{value:.places$e}");
    let chosen = if even.parse::<f64>() == Ok(value) {
        even
    } else {
        shortest
    };
    let (mantissa, exponent) = chosen.split_once('e').unwrap_or((&chosen, "0"));
    let digits = mantissa.chars().filter(char::is_ascii_digit).collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// The digits with their point: whole up to 21 places, a fraction down to six
/// below the point, and an exponent past either.
fn laid_out(digits: &str, exponent: i32) -> String {
    let length = digits.len();
    let places = usize::try_from(exponent.abs()).unwrap_or(0);
    match exponent {
        0..=20 if places + 1 >= length => format!("{digits}{}", "0".repeat(places + 1 - length)),
        0..=20 => {
            let (whole, fraction) = digits.split_at(places + 1);
            format!("{whole}.{fraction}")
        }
        -6..=-1 => format!("0.{}{digits}", "0".repeat(places - 1)),
        _ => {
            let sign = if exponent.is_negative() { '-' } else { '+' };
            match digits.split_at(1) {
                (first, "") => format!("{first}e{sign}{places}"),
                (first, rest) => format!("{first}.{rest}e{sign}{places}"),
            }
        }
    }
}
