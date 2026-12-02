//! Base64 Codec's conversions, `main`'s `src/utils/base64.ts` (`encodeBase64`,
//! `decodeBase64`) and `isValidBase64` of `src/utils/validation.ts`.
//!
//! `encodeBase64` is `TextEncoder` then `btoa`: the UTF-8 bytes of the text in
//! the standard alphabet, padded. `decodeBase64` is `atob` then `TextDecoder`:
//! the forgiving decoding of the HTML standard, then the bytes read as UTF-8,
//! each ill-formed run as U+FFFD and a leading byte order mark dropped.
//!
//! A Rust `String` holds no lone surrogate, which `TextEncoder` writes as
//! U+FFFD. The text reaches the Tool with each one already replaced.

use std::fmt;

/// The standard alphabet, in the order of its values.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// What `TextDecoder` drops from the front of what it decodes.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// A string `atob` rejects with an `InvalidCharacterError`, which
/// `decodeBase64` reports as "Invalid Base64 input".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidBase64;

impl fmt::Display for InvalidBase64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid Base64 input")
    }
}

impl std::error::Error for InvalidBase64 {}

/// `encodeBase64`: the UTF-8 bytes of `text` in Base64, padded with `=`.
pub fn encode(text: &str) -> String {
    btoa(text.as_bytes())
}

/// `btoa` of a string that holds `bytes`, one character each: the standard
/// alphabet, padded with `=`.
pub fn btoa(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk.iter().enumerate().fold(0_u32, |group, (at, &byte)| {
            group + (u32::from(byte) << (16 - 8 * at))
        });
        // A chunk of n bytes fills n + 1 of the four sextets; `=` the rest.
        for at in 0..4 {
            if at <= chunk.len() {
                encoded.push(char::from(ALPHABET[sextet(group, at)]));
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

/// The `at`th sextet of a group of three bytes, from the left.
fn sextet(group: u32, at: usize) -> usize {
    ((group >> (18 - 6 * at)) & 0x3f) as usize
}

/// `isValidBase64`: not empty, a multiple of four characters long, made of
/// letters, digits, `+` and `/`, then at most two `=`. A line break or a space
/// is not valid.
pub fn is_valid(value: &str) -> bool {
    let body = value.trim_end_matches('=');
    let padding = value.len() - body.len();
    !value.is_empty()
        && padding <= 2
        && value.len().is_multiple_of(4)
        && body
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/')
}

/// `decodeBase64`: `atob` of `input`, those bytes read as UTF-8.
pub fn decode(input: &str) -> Result<String, InvalidBase64> {
    atob(input).map(|bytes| text_of(&bytes))
}

/// `atob` of `input`, as the bytes of the string it returns: it drops ASCII
/// whitespace, takes up to two trailing `=` off a length that is a multiple of
/// four, and rejects what is then not Base64 (a character outside the
/// alphabet, or a length one more than a multiple of four).
pub fn atob(input: &str) -> Result<Vec<u8>, InvalidBase64> {
    let mut data: Vec<u8> = input
        .bytes()
        .filter(|byte| !matches!(byte, b'\t' | b'\n' | 0x0c | b'\r' | b' '))
        .collect();
    if data.len().is_multiple_of(4) {
        for _ in 0..2 {
            if data.last() == Some(&b'=') {
                data.pop();
            }
        }
    }
    if data.len() % 4 == 1 || !data.iter().all(|&byte| sextet_value(byte).is_some()) {
        return Err(InvalidBase64);
    }
    let mut bytes = Vec::with_capacity(data.len() / 4 * 3 + 2);
    for chunk in data.chunks(4) {
        let group = chunk.iter().enumerate().fold(0_u32, |group, (at, &byte)| {
            group + (u32::from(sextet_value(byte).unwrap_or(0)) << (18 - 6 * at))
        });
        // n sextets are n * 6 bits: n - 1 whole bytes, the last three of the
        // group's four, and the rest dropped.
        bytes.extend_from_slice(&group.to_be_bytes()[1..chunk.len()]);
    }
    Ok(bytes)
}

/// What `TextDecoder` makes of `bytes`: UTF-8, each ill-formed run as U+FFFD,
/// and a leading byte order mark dropped.
pub fn text_of(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix(BYTE_ORDER_MARK)
        .unwrap_or(&text)
        .to_owned()
}

/// The value of a character of the alphabet.
fn sextet_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
