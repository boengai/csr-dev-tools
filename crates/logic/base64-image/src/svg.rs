//! An SVG's size as an `<img>` reports it: the root's `width` and `height`, in
//! pixels, with what is missing taken from its `viewBox`'s proportions and from
//! the 300 by 150 a replaced element has when it says nothing.

use crate::xml::{self, Root};

/// The largest side a browser reports.
const MAX_SIDE: f64 = 33_554_428.0;
const DEFAULT_WIDTH: f64 = 300.0;
const DEFAULT_HEIGHT: f64 = 150.0;

/// The size of `bytes` read as an SVG document, in UTF-8 or in UTF-16 with its
/// byte order mark, or `None` if it is not well-formed XML with an `svg` root
/// in the SVG namespace.
pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let text = text_of(bytes)?;
    let root = xml::parse(text.strip_prefix('\u{feff}').unwrap_or(&text))?;
    let (width, height) = size(
        attribute(&root, "width").and_then(length),
        attribute(&root, "height").and_then(length),
        attribute(&root, "viewBox").and_then(ratio),
    );
    Some((side(width), side(height)))
}

fn text_of(bytes: &[u8]) -> Option<String> {
    let units = |rest: &[u8], unit: fn([u8; 2]) -> u16| -> Option<String> {
        let (pairs, odd) = rest.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|&pair| unit(pair)).collect();
        odd.is_empty().then_some(())?;
        String::from_utf16(&units).ok()
    };
    if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        units(rest, u16::from_le_bytes)
    } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
        units(rest, u16::from_be_bytes)
    } else {
        String::from_utf8(bytes.to_vec()).ok()
    }
}

fn attribute<'a>(root: &Root<'a>, name: &str) -> Option<&'a str> {
    root.attributes
        .iter()
        .find(|&&(key, _)| key == name)
        .map(|&(_, value)| value)
}

/// The pixels each side gets. A side with no length takes the other's by the
/// `viewBox`'s ratio, or the default, and with neither the size is the default
/// as large as it can be with that ratio, a box 300 by 150.
fn size(width: Option<f64>, height: Option<f64>, ratio: Option<f64>) -> (f64, f64) {
    match (width, height, ratio) {
        (Some(width), Some(height), _) => (width, height),
        (Some(width), None, Some(ratio)) => (width, width / ratio),
        (Some(width), None, None) => (width, DEFAULT_HEIGHT),
        (None, Some(height), Some(ratio)) => (height * ratio, height),
        (None, Some(height), None) => (DEFAULT_WIDTH, height),
        (None, None, Some(ratio)) if ratio >= DEFAULT_WIDTH / DEFAULT_HEIGHT => {
            (DEFAULT_WIDTH, DEFAULT_WIDTH / ratio)
        }
        (None, None, Some(ratio)) => (DEFAULT_HEIGHT * ratio, DEFAULT_HEIGHT),
        (None, None, None) => (DEFAULT_WIDTH, DEFAULT_HEIGHT),
    }
}

/// A side as a whole number of pixels: rounded, and no less than none and no
/// more than a browser reports.
fn side(pixels: f64) -> u32 {
    format!("{:.0}", pixels.round().clamp(0.0, MAX_SIDE))
        .parse()
        .unwrap_or(0)
}

/// A length in pixels, or `None` for `auto`, a percentage and what is no length.
/// A unit of the viewport has no viewport to measure and is none.
fn length(text: &str) -> Option<f64> {
    let text = text.trim_matches([' ', '\t', '\r', '\n', '\x0c']);
    let end = number_end(text)?;
    let value: f64 = text.get(..end)?.parse().ok()?;
    let per_unit = match text.get(end..)?.to_ascii_lowercase().as_str() {
        "" | "px" => 1.0,
        "pt" => 4.0 / 3.0,
        "pc" | "em" => 16.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "q" => 96.0 / 101.6,
        "in" => 96.0,
        "ex" => 9.0,
        "vw" | "vh" | "vmin" | "vmax" => 0.0,
        _ => return None,
    };
    Some(value * per_unit)
}

/// The proportions of a `viewBox` of four numbers, if it is none the box is
/// empty or the numbers are not four.
fn ratio(text: &str) -> Option<f64> {
    let numbers: Vec<f64> = text
        .split([' ', '\t', '\r', '\n', '\x0c', ','])
        .filter(|part| !part.is_empty())
        .map(|part| {
            number_end(part)
                .filter(|&end| end == part.len())
                .and_then(|_| part.parse().ok())
        })
        .collect::<Option<_>>()?;
    let [_, _, width, height] = numbers[..] else {
        return None;
    };
    (width > 0.0 && height > 0.0).then_some(width / height)
}

/// Where the number at the start of `text` ends: a sign, digits with a point
/// before or among them, and an exponent that has digits.
fn number_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes
            .iter()
            .skip(from)
            .take_while(|byte| byte.is_ascii_digit())
            .count()
    };
    let mut end = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let whole = digits(end);
    end += whole;
    let fraction = if bytes.get(end) == Some(&b'.') {
        digits(end + 1)
    } else {
        0
    };
    if whole == 0 && fraction == 0 {
        return None;
    }
    // A point is a part of the number only with digits after it.
    if fraction > 0 {
        end += 1 + fraction;
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let exponent = digits(end + 1 + sign);
        if exponent > 0 {
            end += 1 + sign + exponent;
        }
    }
    Some(end)
}
