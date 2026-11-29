//! The encoded bytes as text: hex, base64, or one character per byte.

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// A guess at the format of `input`: `hex`, `base64` or `binary`.
pub fn detect_protobuf_format(input: &str) -> String {
    let trimmed = input.trim();
    let digits: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    let hex = digits.len() >= 2
        && digits.len().is_multiple_of(2)
        && digits.chars().all(|c| c.is_ascii_hexdigit());
    let base64 = trimmed.len() >= 4
        && trimmed
            .trim_end_matches('=')
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/');
    let format = if hex {
        "hex"
    } else if base64 {
        "base64"
    } else {
        "binary"
    };
    format.to_string()
}

pub(super) fn write_bytes(bytes: &[u8], format: &str) -> String {
    match format {
        "hex" => bytes
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0xF])
            .filter_map(|digit| char::from_digit(digit.into(), 16))
            .collect(),
        "base64" => base64_encode(bytes),
        "binary" => bytes.iter().copied().map(char::from).collect(),
        _ => String::new(),
    }
}

pub(super) fn read_bytes(input: &str, format: &str) -> Result<Vec<u8>, String> {
    match format {
        "base64" => base64_decode(input),
        "hex" => hex_decode(input),
        // A character above U+00FF keeps only its low byte.
        "binary" => Ok(input
            .chars()
            .map(|c| u32::from(c).to_le_bytes()[0])
            .collect()),
        _ => Err(format!("Unknown format: {format}")),
    }
}

pub(super) fn base64_encode(data: &[u8]) -> String {
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let mut group = [0; 4];
        group[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(group);
        // One more character than there are bytes, then padding.
        for (position, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            result.push(if position <= chunk.len() {
                let [index, ..] = (bits >> shift).to_le_bytes();
                char::from(BASE64[usize::from(index & 0x3F)])
            } else {
                '='
            });
        }
    }
    result
}

/// A lenient decoder: padding is ignored wherever it is. A character outside
/// ASCII is refused, but another unknown one only as the first or second of its
/// group of four. Later ones give wrong bytes.
fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    const UNKNOWN: u32 = u32::MAX;

    let characters: Vec<u8> = input.trim().bytes().filter(|byte| *byte != b'=').collect();
    let mut bytes = Vec::new();
    for chunk in characters.chunks(4) {
        let mut sextets = [0; 4];
        for (sextet, character) in sextets.iter_mut().zip(chunk) {
            if !character.is_ascii() {
                return Err("Invalid base64".into());
            }
            *sextet = (0..)
                .zip(BASE64)
                .find(|(_, known)| *known == character)
                .map_or(UNKNOWN, |(value, _)| value);
        }
        let [a, b, c, d] = sextets;
        if a == UNKNOWN || b == UNKNOWN {
            return Err("Invalid base64 character".into());
        }
        // `a` and `b` are below 64. An unknown `c` or `d` sets every bit it
        // reaches.
        let bits = ((a << 18) + (b << 12)) | (c << 6) | d;
        let [_, decoded @ ..] = bits.to_be_bytes();
        // Two characters make one byte, three make two, four make three. A
        // lone character still makes one.
        let count = chunk.len().saturating_sub(1).max(1);
        bytes.extend_from_slice(&decoded[..count]);
    }
    Ok(bytes)
}

fn hex_decode(input: &str) -> Result<Vec<u8>, String> {
    let stripped: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if !stripped.len().is_multiple_of(2) {
        return Err("Invalid hex string: odd length".into());
    }
    let digits = stripped
        .chars()
        .map(|c| c.to_digit(16).and_then(|digit| u8::try_from(digit).ok()))
        .collect::<Option<Vec<u8>>>()
        .ok_or("Invalid hex string: non-hex characters")?;
    Ok(digits
        .chunks(2)
        .map(|pair| pair.iter().fold(0, |byte, digit| byte * 16 + digit))
        .collect())
}
