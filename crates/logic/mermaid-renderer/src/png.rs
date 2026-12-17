//! The size of the PNG file of a diagram: twice what the SVG says it measures.

use crate::text::{is_space, trim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PngSize {
    pub width: u32,
    pub height: u32,
}

const SCALE: f64 = 2.0;

/// The size taken where the SVG gives none.
const FALLBACK: (f64, f64) = (800.0, 600.0);

/// The canvas for `svg`, as the sanitiser wrote it. The root's `width` and
/// `height` count only where both are plain or `px` lengths (Mermaid often
/// says `width="100%"`); the `viewBox` is next. `None` for text without an
/// `<svg>` tag.
pub fn png_size(svg: &str) -> Option<PngSize> {
    let attributes = root_attributes(svg)?;
    let attribute = |name: &str| {
        attributes
            .iter()
            .find(|(found, _)| *found == name)
            .map(|(_, value)| *value)
    };
    let lengths = attribute("width")
        .and_then(pixel_length)
        .zip(attribute("height").and_then(pixel_length));
    let said = lengths.or_else(|| attribute("viewBox").and_then(view_box_size));
    let (width, height) = said
        .filter(|(width, height)| is_size(*width) && is_size(*height))
        .unwrap_or(FALLBACK);
    Some(PngSize {
        width: canvas_length(width * SCALE),
        height: canvas_length(height * SCALE),
    })
}

/// Not zero and not `NaN`.
fn is_size(length: f64) -> bool {
    length != 0.0 && !length.is_nan()
}

/// What a canvas takes of a length: the whole pixels, none below zero.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a float cast saturates, and a canvas drops the fraction"
)]
fn canvas_length(length: f64) -> u32 {
    length as u32
}

/// The attributes of the first `<svg>` tag, each with its quoted value.
fn root_attributes(svg: &str) -> Option<Vec<(&str, &str)>> {
    let (_, mut rest) = svg.split_once("<svg")?;
    if !rest.starts_with(|c: char| is_space(c) || c == '>' || c == '/') {
        return None;
    }
    let mut found = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| is_space(c) || c == '/');
        if rest.is_empty() || rest.starts_with('>') {
            return Some(found);
        }
        let end = rest
            .find(|c: char| is_space(c) || matches!(c, '=' | '>' | '/'))
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at_checked(end.max(1))?;
        let Some(quoted) = after.strip_prefix("=\"") else {
            rest = after;
            continue;
        };
        let (value, after) = quoted.split_once('"')?;
        found.push((name, value));
        rest = after;
    }
}

/// `/^\s*\d+(?:\.\d+)?(?:px)?\s*$/`, read as a number.
fn pixel_length(text: &str) -> Option<f64> {
    let text = trim(text);
    let number = text.strip_suffix("px").unwrap_or(text);
    let (whole, fraction) = match number.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (number, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    (digits(whole) && fraction.is_none_or(digits))
        .then(|| number.parse().ok())
        .flatten()
}

/// The third and fourth numbers of `min-x min-y width height`, the list split
/// at runs of spaces and commas.
fn view_box_size(view_box: &str) -> Option<(f64, f64)> {
    let separator = |c: char| is_space(c) || c == ',';
    let mut rest = view_box;
    let mut parts = Vec::new();
    while let Some((part, after)) = rest.split_once(separator) {
        parts.push(part);
        rest = after.trim_start_matches(separator);
    }
    parts.push(rest);
    let number = |index: usize| parts.get(index).and_then(|part| leading_number(part));
    number(2).zip(number(3))
}

/// The decimal number `text` starts with, as `parseFloat` reads it.
fn leading_number(text: &str) -> Option<f64> {
    let numeric = |c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E');
    let end = text.find(|c| !numeric(c)).unwrap_or(text.len());
    (1..=end)
        .rev()
        .find_map(|length| text.get(..length)?.parse().ok())
}
