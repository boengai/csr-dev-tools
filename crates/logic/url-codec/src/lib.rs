//! URL Encoder/Decoder's codec, `main`'s `UrlEncoder.tsx`: JavaScript's
//! `encodeURIComponent` and `decodeURIComponent`, whose results the Tool
//! shows as they are.
//!
//! A Rust `String` holds no lone surrogate, which `encodeURIComponent` rejects
//! with a `URIError`. The text reaches the Tool with each one already
//! replaced by U+FFFD, so encoding never fails here.

use std::fmt;

/// The characters `encodeURIComponent` leaves as they are, besides letters
/// and digits.
const UNESCAPED: &str = "-_.!~*'()";

/// A `%` that does not start a valid UTF-8 sequence of `%XX` escapes, which
/// `decodeURIComponent` rejects with a `URIError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidEscape;

impl fmt::Display for InvalidEscape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URI malformed")
    }
}

impl std::error::Error for InvalidEscape {}

/// The capital hex digits an escape is written with.
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// `encodeURIComponent`: every UTF-8 byte of `text` as `%XX`, in capitals,
/// except those of the letters, digits and ``-_.!~*'()``.
pub fn encode_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || UNESCAPED.contains(ch) {
            encoded.push(ch);
            continue;
        }
        let mut utf8 = [0; 4];
        for byte in ch.encode_utf8(&mut utf8).bytes() {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0xf)]));
        }
    }
    encoded
}

/// `decodeURIComponent`: each run of `%XX` escapes read as UTF-8, and every
/// other character as it is. A `%` without two hex digits after it, and a run
/// that is not well-formed UTF-8 (a truncated or overlong sequence, a
/// surrogate, a code point past U+10FFFF), is an [`InvalidEscape`].
pub fn decode_component(text: &str) -> Result<String, InvalidEscape> {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('%') {
        decoded.push_str(before);
        let (ch, tail) = decode_char(after)?;
        decoded.push(ch);
        rest = tail;
    }
    decoded.push_str(rest);
    Ok(decoded)
}

/// The character the escapes stand for, and what follows them. `text` is what
/// follows the first escape's `%`.
fn decode_char(text: &str) -> Result<(char, &str), InvalidEscape> {
    let (lead, mut rest) = hex_byte(text)?;
    let length = match lead {
        0x00..=0x7f => return Ok((char::from(lead), rest)),
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        // A continuation byte on its own, or a lead of five bytes or more.
        _ => return Err(InvalidEscape),
    };
    let mut bytes = [lead, 0, 0, 0];
    for byte in bytes.iter_mut().take(length).skip(1) {
        let (next, tail) = hex_byte(rest.strip_prefix('%').ok_or(InvalidEscape)?)?;
        *byte = next;
        rest = tail;
    }
    let decoded = std::str::from_utf8(&bytes[..length]).map_err(|_| InvalidEscape)?;
    Ok((decoded.chars().next().ok_or(InvalidEscape)?, rest))
}

/// The byte that the two hex digits at the start of `text` write, and what
/// follows them.
fn hex_byte(text: &str) -> Result<(u8, &str), InvalidEscape> {
    let digits = text.get(..2).ok_or(InvalidEscape)?;
    // `from_str_radix` takes a sign, which an escape does not.
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(InvalidEscape);
    }
    let byte = u8::from_str_radix(digits, 16).map_err(|_| InvalidEscape)?;
    Ok((byte, text.get(2..).ok_or(InvalidEscape)?))
}

#[cfg(test)]
mod tests;
