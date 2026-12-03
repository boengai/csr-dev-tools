//! Numbers as JavaScript reads and writes them, where the expression and the
//! editors depend on it.

/// What `\s` and `String.prototype.trim` take: Rust's `White_Space` without
/// U+0085, and with U+FEFF.
fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `String(value)`: the shortest text that reads back as the same number, in
/// an exponent from 1e21 up and under 1e-6, and no sign on zero.
pub(crate) fn js_text(value: f64) -> String {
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
    if !(1e-6..1e21).contains(&value.abs()) {
        let text = format!("{value:e}");
        return match text.split_once('e') {
            Some((digits, exponent)) if !exponent.starts_with('-') => {
                format!("{digits}e+{exponent}")
            }
            _ => text,
        };
    }
    value.to_string()
}

/// `parseInt(text, 10)`: the whole number a text starts with, after its
/// leading whitespace and a sign. `None` is NaN. Zero has no sign.
pub(crate) fn parse_int(text: &str) -> Option<f64> {
    let text = text.trim_start_matches(is_js_whitespace);
    let (sign, rest) = if let Some(rest) = text.strip_prefix('-') {
        (-1.0, rest)
    } else {
        (1.0, text.strip_prefix('+').unwrap_or(text))
    };
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let digits = rest.get(..end).filter(|digits| !digits.is_empty())?;
    Some(sign * digits.parse::<f64>().ok()? + 0.0)
}

/// Whether a number box's text is one `Number(text)` takes: an empty box is 0,
/// and a number may be `Infinity`, in decimal or in a `0x`, `0o` or `0b` form.
/// `TextInput` hands a change on only if it is.
pub(crate) fn is_number(text: &str) -> bool {
    let text = text.trim_matches(is_js_whitespace);
    if text.is_empty() {
        return true;
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned == "Infinity" {
        return true;
    }
    let radix = |prefix: [&str; 2], radix: u32| {
        let digits = text
            .strip_prefix(prefix[0])
            .or_else(|| text.strip_prefix(prefix[1]));
        digits.is_some_and(|digits| !digits.is_empty() && digits.chars().all(|c| c.is_digit(radix)))
    };
    let decimal = unsigned
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'E' | b'+' | b'-'));
    (decimal && text.parse::<f64>().is_ok())
        || radix(["0x", "0X"], 16)
        || radix(["0b", "0B"], 2)
        || radix(["0o", "0O"], 8)
}
