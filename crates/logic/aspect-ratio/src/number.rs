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

/// A `0x`, `0o` or `0b` integer's digits, of any length, as the float nearest
/// to it, as V8 reads it: the bits are collected, the first 53 from the first
/// set one kept, and a half above them rounds to even.
fn radix_integer(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let width = radix.trailing_zeros();
    let mut bits = Vec::with_capacity(digits.len() * 4);
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else {
            return f64::NAN;
        };
        bits.extend((0..width).rev().map(|at| (digit >> at) & 1 == 1));
    }
    let first = bits.iter().position(|bit| *bit).unwrap_or(bits.len());
    nearest_float(&bits[first..])
}

/// How many bits a float's significand holds.
const SIGNIFICAND_BITS: usize = 53;

/// The float nearest the integer whose bits are `bits`, most significant
/// first and the first one set: ties go to the even one, and a number past
/// the largest float is infinite.
fn nearest_float(bits: &[bool]) -> f64 {
    let kept = bits.len().min(SIGNIFICAND_BITS);
    let mut significand = bits[..kept]
        .iter()
        .fold(0_u64, |so_far, bit| so_far * 2 + u64::from(*bit));
    if let Some((half, below)) = bits[kept..].split_first()
        && *half
        && (significand & 1 == 1 || below.contains(&true))
    {
        significand += 1;
    }
    let scale = 2.0_f64.powi(i32::try_from(bits.len() - kept).unwrap_or(i32::MAX));
    let (high, low) = (significand >> 32, significand & 0xFFFF_FFFF);
    let value = |part: u64| f64::from(u32::try_from(part).unwrap_or(u32::MAX));
    (value(high) * 4_294_967_296.0 + value(low)) * scale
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
/// like beyond; `-0` is `0`. A number that is exactly halfway between two
/// texts of the shortest length, both of which read back as it, is written
/// with the even last digit, as V8 does.
pub fn to_js_string(value: f64) -> String {
    even_at_a_tie(value, shortest(value))
}

/// The shortest text that reads back as `value`, as Rust writes it, laid out
/// as `toString` lays it out.
fn shortest(value: f64) -> String {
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

/// Rust writes a tie with the digit rounded up, and JavaScript with the even
/// one. A float is halfway between two texts of `places` decimal places when
/// it is an odd whole number of the 2^-(`places` + 1) (scaling by a power of 2
/// loses nothing). So when `text` ends on an odd digit, `value` is a tie if
/// that holds and the text with that digit one less reads back as `value` too.
fn even_at_a_tie(value: f64, text: String) -> String {
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text.as_str(), "0"));
    let Some(at) = mantissa.rfind(|c: char| matches!(c, '1'..='9')) else {
        return text;
    };
    let Some(last) = mantissa.as_bytes().get(at).copied() else {
        return text;
    };
    let fraction = mantissa
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len());
    let places =
        i64::try_from(fraction).unwrap_or_default() - exponent.parse::<i64>().unwrap_or_default();
    let scaled = value.abs() * 2.0_f64.powi(i32::try_from(places + 1).unwrap_or(i32::MAX));
    let odd_whole = scaled.fract() == 0.0 && scaled % 2.0 > 0.0;
    if !odd_whole || !matches!(last, b'1' | b'3' | b'5' | b'7' | b'9') {
        return text;
    }
    let mut lower = text.clone();
    lower.replace_range(at..=at, &char::from(last - 1).to_string());
    if lower.parse::<f64>() == Ok(value) {
        lower
    } else {
        text
    }
}
