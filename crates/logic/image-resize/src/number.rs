//! The number a size box holds, `main`'s `parseDimension`.

/// The characters JavaScript's `Number()` trims: its white space and line
/// terminators.
fn is_space(letter: char) -> bool {
    matches!(
        letter,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `Number(text)`: an empty or blank text is 0, a text that is not a number is
/// NaN. It reads a decimal with an optional sign, fraction and exponent,
/// `Infinity`, and an unsigned hexadecimal, octal or binary integer.
pub fn js_number(text: &str) -> f64 {
    let text = text.trim_matches(is_space);
    if text.is_empty() {
        return 0.0;
    }
    if let Some(value) = radix_number(text) {
        return value;
    }
    let (negative, unsigned) = match (text.strip_prefix('-'), text.strip_prefix('+')) {
        (Some(rest), _) => (true, rest),
        (None, Some(rest)) => (false, rest),
        (None, None) => (false, text),
    };
    let magnitude = if unsigned == "Infinity" {
        f64::INFINITY
    } else if is_decimal(unsigned) {
        unsigned.parse().unwrap_or(f64::NAN)
    } else {
        return f64::NAN;
    };
    if negative { -magnitude } else { magnitude }
}

/// `0x1F`, `0o17` and `0b101`: no sign, at least one digit.
fn radix_number(text: &str) -> Option<f64> {
    let digits = text.get(2..)?;
    let radix = match text.get(..2)? {
        "0x" | "0X" => 16,
        "0o" | "0O" => 8,
        "0b" | "0B" => 2,
        _ => return None,
    };
    if digits.is_empty() {
        return Some(f64::NAN);
    }
    let mut value = 0.0_f64;
    for letter in digits.chars() {
        let Some(digit) = letter.to_digit(radix) else {
            return Some(f64::NAN);
        };
        value = value * f64::from(radix) + f64::from(digit);
    }
    Some(value)
}

/// Whether `text`, which has had its one sign taken off, can be a decimal
/// literal: made only of digits, a point, an exponent mark and the exponent's
/// sign. Rust's own parse reads what is in the grammar
/// (`1.`, `.5`, `1e+5`) and refuses the rest, but it also reads `inf`, `infinity`
/// and `nan`, which JavaScript's `Number` does not, and none of those is made of
/// these characters.
fn is_decimal(text: &str) -> bool {
    !text.starts_with(['+', '-'])
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'E' | b'+' | b'-'))
}

/// What a size box holds, `main`'s `parseDimension`: the number it reads,
/// rounded, when that is more than 0; blank, 0, negative and not a number are
/// none.
pub fn parse_dimension(text: &str) -> Option<f64> {
    let rounded = js_number(text).round();
    (rounded.is_finite() && rounded > 0.0).then_some(rounded)
}
