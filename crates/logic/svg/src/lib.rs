//! SVG Viewer's optimizer, `main`'s `optimizeSvg` (`src/utils/svg-optimize.ts`):
//! the same nine replacements in the same order, each a JavaScript regular
//! expression there and a scan here, so that no input makes one take longer
//! than its length. A failed scan never starts over from a later point in the
//! text it has already read.
//!
//! It is text work, not an SVG parser: it removes what the expressions match,
//! wherever it is, including inside a string or a CDATA section.

use std::fmt;
use std::iter::Peekable;
use std::str::CharIndices;

/// What `optimizeSvg` returns, `main`'s `SvgOptimizeResult`. Sizes are bytes,
/// as `new Blob([text]).size` counts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Optimized {
    pub optimized: String,
    pub optimized_size: usize,
    pub original_size: usize,
    /// `<bytes saved> bytes (<percent>%)`.
    pub savings: String,
}

impl fmt::Display for Optimized {
    /// What SVG Viewer says beside the source it made.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Optimized: {} B → {} B (saved {})",
            self.original_size, self.optimized_size, self.savings
        )
    }
}

/// `optimizeSvg(svg)`.
pub fn optimize(svg: &str) -> Optimized {
    let mut text = remove_xml_declarations(svg);
    text = remove_spans(&text, "<!--", "-->");
    text = remove_spans(&text, "<metadata", "</metadata>");
    text = remove_spans(&text, "<title", "</title>");
    text = remove_spans(&text, "<desc", "</desc>");
    text = remove_empty_attributes(&text);
    text = collapse_whitespace(&text);
    text = remove_whitespace_between_tags(&text);
    let optimized = text.trim_matches(is_space).to_owned();
    let (original_size, optimized_size) = (svg.len(), optimized.len());
    let saved = original_size.saturating_sub(optimized_size);
    Optimized {
        savings: format!("{saved} bytes ({}%)", percent(saved, original_size)),
        optimized,
        optimized_size,
        original_size,
    }
}

/// `((saved / original) * 100).toFixed(1)`, and `0.0` for no original.
#[expect(
    clippy::cast_precision_loss,
    reason = "a size that does not fit in a double's 53 bits is not one a page can hold"
)]
fn percent(saved: usize, original: usize) -> String {
    if original == 0 {
        return "0.0".to_owned();
    }
    let value = (saved as f64 / original as f64) * 100.0;
    // `toFixed` takes the larger of two equally near numbers, where `{:.1}`
    // takes the even one. A tie is a value that is a quarter or three
    // quarters exactly, which is an odd whole number once `* 4.0`. Bits are
    // compared, because a double is no more than equal to itself.
    let quarters = value * 4.0;
    if (quarters % 2.0).to_bits() == 1.0_f64.to_bits() {
        return format!("{:.1}", (value * 10.0).ceil() / 10.0);
    }
    format!("{value:.1}")
}

/// JavaScript's `\s`: its white space and line terminators.
fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// The text from byte `start`, which is the start of a character.
fn tail(text: &str, start: usize) -> &str {
    text.get(start..).unwrap_or_default()
}

/// The text between two bytes that start a character.
fn between(text: &str, start: usize, end: usize) -> &str {
    text.get(start..end).unwrap_or_default()
}

/// Where `needle`, in ASCII, starts at or after `start` in `text`, in any case
/// (`/i`: the flag folds ASCII, and no other character folds to it).
fn find(text: &str, start: usize, needle: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let last = bytes.len().checked_sub(needle.len())?;
    (start..=last).find(|&at| {
        bytes
            .get(at..at + needle.len())
            .is_some_and(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
    })
}

/// The end of the white space that starts at `start`.
fn space_end(text: &str, start: usize) -> usize {
    let width: usize = tail(text, start)
        .chars()
        .take_while(|c| is_space(*c))
        .map(char::len_utf8)
        .sum();
    start + width
}

/// Every place `needle`, in ASCII, starts in `text`, in any case. The scans
/// below walk it, a walk that ends, and not a cursor they move themselves.
fn starts<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.as_bytes()
        .windows(needle.len())
        .enumerate()
        .filter(|(_, window)| window.eq_ignore_ascii_case(needle.as_bytes()))
        .map(|(at, _)| at)
}

/// Reads `chars` on to the first one at or after byte `end`.
fn skip_to(chars: &mut Peekable<CharIndices<'_>>, end: usize) {
    while chars.next_if(|(at, _)| *at < end).is_some() {}
}

/// `/<\?xml[^?]*\?>\s*/gi`, removed.
fn remove_xml_declarations(text: &str) -> String {
    let (mut out, mut copied, mut search) = (String::new(), 0, 0);
    for at in starts(text, "<?xml") {
        if at < search {
            continue;
        }
        let body = at + "<?xml".len();
        // `[^?]*` stops at the first `?`, which must close the declaration.
        // None left means no later start has one either.
        let Some(mark) = tail(text, body).find('?').map(|offset| body + offset) else {
            break;
        };
        if tail(text, mark + 1).starts_with('>') {
            out.push_str(between(text, copied, at));
            copied = space_end(text, mark + 2);
            search = copied;
        } else {
            search = body;
        }
    }
    out.push_str(tail(text, copied));
    out
}

/// `/<open[\s\S]*?close/gi`, removed: each `open` with the first `close` after
/// it. Once one has none, no later `open` has either.
fn remove_spans(text: &str, open: &str, close: &str) -> String {
    let (mut out, mut copied) = (String::new(), 0);
    for start in starts(text, open) {
        if start < copied {
            continue;
        }
        let Some(end) = find(text, start + open.len(), close) else {
            break;
        };
        out.push_str(between(text, copied, start));
        copied = end + close.len();
    }
    out.push_str(tail(text, copied));
    out
}

/// `/\s+\w+=""/g`, removed: white space, a word, and an empty value.
fn remove_empty_attributes(text: &str) -> String {
    let (mut out, mut chars) = (String::new(), text.char_indices().peekable());
    while let Some((at, c)) = chars.next() {
        if !is_space(c) {
            out.push(c);
            continue;
        }
        let spaces = space_end(text, at);
        let word: usize = tail(text, spaces)
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        let name = spaces + word;
        if word > 0 && tail(text, name).starts_with("=\"\"") {
            skip_to(&mut chars, name + "=\"\"".len());
        } else {
            out.push_str(between(text, at, spaces));
            skip_to(&mut chars, spaces);
        }
    }
    out
}

/// `/\s{2,}/g` as one space.
fn collapse_whitespace(text: &str) -> String {
    let (mut out, mut chars) = (String::new(), text.chars().peekable());
    while let Some(c) = chars.next() {
        if !is_space(c) {
            out.push(c);
            continue;
        }
        let mut run = 1;
        while chars.next_if(|next| is_space(*next)).is_some() {
            run += 1;
        }
        out.push(if run > 1 { ' ' } else { c });
    }
    out
}

/// `/>\s+</g` as `><`.
fn remove_whitespace_between_tags(text: &str) -> String {
    let (mut out, mut chars) = (String::new(), text.char_indices().peekable());
    while let Some((at, c)) = chars.next() {
        out.push(c);
        if c == '>' {
            let end = space_end(text, at + 1);
            if tail(text, end).starts_with('<') {
                skip_to(&mut chars, end);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
