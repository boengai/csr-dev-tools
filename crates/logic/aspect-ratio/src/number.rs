//! Numbers as JavaScript reads and writes them: `main`'s `aspect-ratio.ts`
//! takes a dimension from a box with `Number(text)`, rounds with `Math.round`
//! and shows the result with `toString()`, and what a box may hold, and what
//! the result reads as, follow from those.

/// `text` without the whitespace JavaScript's `String.prototype.trim` removes
/// from each end: its `WhiteSpace` and `LineTerminator`. That set holds U+FEFF,
/// which Rust's `str::trim` keeps, and leaves out U+0085, which it removes.
pub fn trim_js(text: &str) -> &str {
    text.trim_matches(|c| {
        matches!(
            c,
            '\t' | '\n'
                | '\u{000B}'
                | '\u{000C}'
                | '\r'
                | ' '
                | '\u{00A0}'
                | '\u{1680}'
                | '\u{2000}'
                ..='\u{200A}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202F}'
                    | '\u{205F}'
                    | '\u{3000}'
                    | '\u{FEFF}'
        )
    })
}

/// `Number(text)`: NaN for what is not a number. A blank text is 0, a sign
/// and `Infinity` are read, and so are `0x`, `0o` and `0b` integers, which
/// take no sign.
pub fn to_number(text: &str) -> f64 {
    let text = trim_js(text);
    if text.is_empty() {
        return 0.0;
    }
    if let Some((prefix, digits)) = text.split_at_checked(2) {
        match prefix {
            "0x" | "0X" => return radix_integer(digits, 16),
            "0o" | "0O" => return radix_integer(digits, 8),
            "0b" | "0B" => return radix_integer(digits, 2),
            _ => {}
        }
    }
    decimal(text)
}

fn radix_integer(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let mut exact = Some(0_u128);
    let mut approximate = 0.0_f64;
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else {
            return f64::NAN;
        };
        exact = exact
            .and_then(|so_far| so_far.checked_mul(u128::from(radix)))
            .and_then(|so_far| so_far.checked_add(u128::from(digit)));
        approximate = approximate * f64::from(radix) + f64::from(digit);
    }
    // The decimal text of an integer reads as the float nearest to it.
    exact.map_or(approximate, |exact| {
        exact.to_string().parse().unwrap_or(f64::NAN)
    })
}

/// A `StrDecimalLiteral`: a sign, then `Infinity` or digits with an optional
/// point and exponent. Rust's own parser reads more (`inf`, `nan`), so the
/// text is checked against JavaScript's grammar first.
fn decimal(text: &str) -> f64 {
    let (negative, body) = match (text.strip_prefix('-'), text.strip_prefix('+')) {
        (Some(body), _) => (true, body),
        (None, Some(body)) => (false, body),
        (None, None) => (false, text),
    };
    if body == "Infinity" {
        return if negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if !is_decimal_body(body.as_bytes()) {
        return f64::NAN;
    }
    text.parse().unwrap_or(f64::NAN)
}

/// `digits [. digits] [exponent]` or `. digits [exponent]`.
fn is_decimal_body(body: &[u8]) -> bool {
    let digits = |from: usize| {
        body[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let whole = digits(0);
    let mut at = whole;
    let mut fraction = 0;
    if body.get(at) == Some(&b'.') {
        fraction = digits(at + 1);
        at += 1 + fraction;
    }
    if whole + fraction == 0 {
        return false;
    }
    if matches!(body.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(body.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        let exponent = digits(at);
        if exponent == 0 {
            return false;
        }
        at += exponent;
    }
    at == body.len()
}

/// `Math.round`: halves go up, toward positive infinity.
pub fn round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// `value.toString()`: no exponent from 1e-6 up to 1e21, and `e+21` and the
/// like beyond; `-0` is `0`.
pub fn to_js_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let size = value.abs();
    if (1e-6..1e21).contains(&size) {
        return value.to_string();
    }
    let shown = format!("{value:e}");
    match shown.split_once('e') {
        Some((digits, exponent)) if !exponent.starts_with('-') => format!("{digits}e+{exponent}"),
        _ => shown,
    }
}
