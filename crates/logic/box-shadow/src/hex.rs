//! `hexToRgba`, as JavaScript runs it: on UTF-16 code units, with `parseInt`.

use logic_aspect_ratio::{to_js_string, trim_js};

use crate::alpha_channel;

/// `parseInt(text, 16)`: the hex digits `text` starts with, after white space
/// and a sign and an optional `0x`; NaN when it starts with none.
fn parse_int_16(text: &[u16]) -> f64 {
    let text = String::from_utf16_lossy(text);
    let text = trim_js(&text);
    let (negative, rest) = match (text.strip_prefix('-'), text.strip_prefix('+')) {
        (Some(rest), _) => (true, rest),
        (_, Some(rest)) => (false, rest),
        _ => (false, text),
    };
    let rest = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .unwrap_or(rest);
    let mut value: Option<f64> = None;
    for digit in rest.chars().map_while(|c| c.to_digit(16)) {
        value = Some(value.unwrap_or(0.0) * 16.0 + f64::from(digit));
    }
    match value {
        Some(number) if negative => -number,
        Some(number) => number,
        None => f64::NAN,
    }
}

/// `hex.slice(from, to)` on code units.
fn slice(units: &[u16], from: usize, to: usize) -> &[u16] {
    units.get(from..to.min(units.len())).unwrap_or(&[])
}

/// `main`'s `hexToRgba(hex, alpha)`: `rgba(r, g, b, a)` with `a` the percentage
/// rounded to two places. The first `#` goes, and a text of three code units
/// is read as `#rgb`. A text that is no colour gives `NaN` channels, as it
/// does there.
pub fn hex_to_rgba(hex: &str, alpha: f64) -> String {
    let clean = hex.replacen('#', "", 1);
    let units: Vec<u16> = clean.encode_utf16().collect();
    let full: Vec<u16> = if units.len() == 3 {
        units.iter().flat_map(|&unit| [unit, unit]).collect()
    } else {
        units
    };
    let [r, g, b] = [(0, 2), (2, 4), (4, 6)].map(|(from, to)| parse_int_16(slice(&full, from, to)));
    let a = alpha_channel(alpha);
    let [r, g, b, a] = [r, g, b, a].map(to_js_string);
    format!("rgba({r}, {g}, {b}, {a})")
}
