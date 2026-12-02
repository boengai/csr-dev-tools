//! HTML Entity Converter's conversions, `main`'s `src/utils/html-entity.ts`
//! (`encodeHtmlEntities`, `decodeHtmlEntities`).
//!
//! `encodeHtmlEntities` walks the text by code point. A character in the
//! table of 21 named entities is written as its name in [`EncodeMode::Named`];
//! any other character above U+007F, and `<`, `>`, `&`, `"` and `'` in either
//! mode, is written as `&#<code point>;`.
//!
//! `decodeHtmlEntities` is three passes over the whole text, each on the
//! result of the one before: the 21 names, one after another in the table's
//! order (so `&amp;lt;` becomes `<`, since `&amp;` goes first); then every
//! `&#<digits>;`, then every `&#x<hex digits>;`. The last two are
//! `String.fromCharCode` of the number: its low 16 bits, one UTF-16 code unit,
//! so `&#128512;` is U+F600 and not 😀, and two surrogates written one after
//! the other make one character. They are done on UTF-16 code units, and a
//! surrogate left alone is U+FFFD in the result, as the page shows it: a Rust
//! `String` holds none.

use std::borrow::Cow;
use std::fmt::{self, Write};

/// The named entities, in the order `main`'s table lists them, which is the
/// order they are decoded in.
const NAMED: [(char, &str); 21] = [
    ('&', "&amp;"),
    ('<', "&lt;"),
    ('>', "&gt;"),
    ('"', "&quot;"),
    ('\'', "&#39;"),
    ('©', "&copy;"),
    ('®', "&reg;"),
    ('™', "&trade;"),
    ('€', "&euro;"),
    ('£', "&pound;"),
    ('¥', "&yen;"),
    ('¢', "&cent;"),
    ('§', "&sect;"),
    ('°', "&deg;"),
    ('±', "&plusmn;"),
    ('×', "&times;"),
    ('÷', "&divide;"),
    ('…', "&hellip;"),
    ('—', "&mdash;"),
    ('–', "&ndash;"),
    ('\u{a0}', "&nbsp;"),
];

/// What `&#<digits>;` and `&#x<hex digits>;` start with, as UTF-16 code units.
const DECIMAL: &[u16] = &[b'&' as u16, b'#' as u16];
const HEX: &[u16] = &[b'&' as u16, b'#' as u16, b'x' as u16];

/// The two forms of `encodeHtmlEntities`'s `mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeMode {
    /// A name where the table has one, and a number elsewhere.
    Named,
    /// A number for every character that is escaped.
    Numeric,
}

/// What `encodeHtmlEntities` and `decodeHtmlEntities` throw for no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyInput;

impl fmt::Display for EmptyInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Empty input")
    }
}

impl std::error::Error for EmptyInput {}

/// `encodeHtmlEntities`.
pub fn encode(input: &str, mode: EncodeMode) -> Result<String, EmptyInput> {
    if input.is_empty() {
        return Err(EmptyInput);
    }
    let mut encoded = String::with_capacity(input.len());
    for char in input.chars() {
        let name = NAMED.iter().find(|&&(named, _)| named == char);
        match name {
            Some(&(_, entity)) if mode == EncodeMode::Named => encoded.push_str(entity),
            _ if u32::from(char) > 127 || "<>&\"'".contains(char) => {
                // Writing to a `String` cannot fail.
                write!(encoded, "&#{};", u32::from(char)).unwrap_or(());
            }
            _ => encoded.push(char),
        }
    }
    Ok(encoded)
}

/// `decodeHtmlEntities`.
pub fn decode(input: &str) -> Result<String, EmptyInput> {
    if input.is_empty() {
        return Err(EmptyInput);
    }
    let named = NAMED
        .iter()
        .fold(input.to_owned(), |text, &(char, entity)| {
            // Most texts hold few of the names: a copy for each would cost
            // the whole text 21 times.
            if text.contains(entity) {
                text.replace(entity, char.encode_utf8(&mut [0; 4]))
            } else {
                text
            }
        });
    // No `&#` left: no number to decode, and no text to turn into UTF-16.
    if !named.contains("&#") {
        return Ok(named);
    }
    let units: Vec<u16> = named.encode_utf16().collect();
    let decimal = replace_numbers(&units, DECIMAL, u8::is_ascii_digit, decimal_unit);
    let hex = replace_numbers(&decimal, HEX, u8::is_ascii_hexdigit, hex_unit);
    Ok(String::from_utf16_lossy(&hex))
}

/// The ASCII byte of a code unit, if it is one.
fn ascii(unit: u16) -> Option<u8> {
    u8::try_from(unit).ok().filter(u8::is_ascii)
}

/// The digits of the number written at `at`, `<prefix><digits>;`, if one is:
/// what the regular expression `/<prefix>(<digit>+);/` matches there.
fn number_at<'a>(
    units: &'a [u16],
    at: usize,
    prefix: &[u16],
    is_digit: fn(&u8) -> bool,
) -> Option<&'a [u16]> {
    let rest = units[at..].strip_prefix(prefix)?;
    let count = rest
        .iter()
        .take_while(|&&unit| ascii(unit).as_ref().is_some_and(is_digit))
        .count();
    (count > 0 && rest.get(count) == Some(&u16::from(b';'))).then(|| &rest[..count])
}

/// Replaces each `<prefix><digits>;` in `units` with the code unit of its
/// number, as the regular expression `/<prefix>(<digit>+);/g` does with
/// `String.fromCharCode`: left to right, never inside a match, and what
/// stands in a match's place is not looked at again. Units with no number
/// are not copied.
fn replace_numbers<'a>(
    units: &'a [u16],
    prefix: &[u16],
    is_digit: fn(&u8) -> bool,
    unit_of: fn(&[u16]) -> u16,
) -> Cow<'a, [u16]> {
    if !(0..units.len()).any(|at| number_at(units, at, prefix, is_digit).is_some()) {
        return Cow::Borrowed(units);
    }
    let mut replaced = Vec::with_capacity(units.len());
    // How many units of the match being replaced are still to be passed over.
    let mut skip = 0_usize;
    for (at, &unit) in units.iter().enumerate() {
        if skip > 0 {
            skip -= 1;
            continue;
        }
        if let Some(digits) = number_at(units, at, prefix, is_digit) {
            replaced.push(unit_of(digits));
            skip = prefix.len() + digits.len();
        } else {
            replaced.push(unit);
        }
    }
    Cow::Owned(replaced)
}

/// `String.fromCharCode(Number(digits))`: the number as a double, then its
/// remainder modulo 65,536. A string of digits too long for a double is
/// infinity, which is 0.
fn decimal_unit(digits: &[u16]) -> u16 {
    let text: String = digits
        .iter()
        .filter_map(|&unit| ascii(unit))
        .map(char::from)
        .collect();
    let number: f64 = text.parse().unwrap_or(f64::INFINITY);
    if number.is_finite() {
        // Not negative, so the remainder is in 0..65,536.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the remainder is a whole number in 0..65,536"
        )]
        let unit = (number % 65_536.0) as u16;
        unit
    } else {
        0
    }
}

/// `String.fromCharCode(Number.parseInt(digits, 16))`: the number as the
/// nearest double, a tie going to the even one, then its low 16 bits. It reads
/// the digits as they come, so a number takes no memory of its own.
fn hex_unit(digits: &[u16]) -> u16 {
    let mut bits = digits
        .iter()
        .filter_map(|&unit| char::from_u32(u32::from(unit))?.to_digit(16))
        .flat_map(|digit| (0..4).rev().map(move |at| (digit >> at) % 2 == 1))
        .skip_while(|&bit| !bit);
    let mut mantissa = 0_u64;
    for bit in bits.by_ref().take(53) {
        mantissa = mantissa * 2 + u64::from(bit);
    }
    // What is left is the bits the double cannot hold. From 16 of them up the
    // number has no low bits, and from 2^1024 up it is infinity, which is 0
    // as well, so no more than 16 are looked at.
    let (mut count, mut first, mut more) = (0_u32, false, false);
    for bit in bits.take(16) {
        if count == 0 {
            first = bit;
        } else {
            more = more || bit;
        }
        count += 1;
    }
    if count == 16 {
        return 0;
    }
    // The first of them says whether the mantissa is rounded up, unless it is
    // a tie, which goes to the even one.
    if first && (more || mantissa % 2 == 1) {
        mantissa += 1;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the low 16 bits are what is wanted"
    )]
    let unit = (mantissa << count) as u16;
    unit
}

#[cfg(test)]
mod tests;
