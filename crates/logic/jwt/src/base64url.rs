//! A `Base64URL` segment as `main`'s `base64UrlDecode` reads it: `-` and `_` made
//! `+` and `/`, padded, and handed to `atob`, which discards the bits left over
//! at the end instead of asking for them to be zero.

/// The bytes of a segment of the URL-safe alphabet, or `None` for a character
/// outside it and for a length that is one more than a multiple of four (`atob`
/// throws there).
pub(crate) fn decode(segment: &str) -> Option<Vec<u8>> {
    if segment.len() % 4 == 1 {
        return None;
    }
    let mut bytes = Vec::with_capacity(segment.len() / 4 * 3 + 2);
    let mut bits = 0_u32;
    let mut held = 0_u32;
    for digit in segment.bytes() {
        bits = bits * 64 + sextet(digit)?;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from(bits >> held & 0xff).ok()?);
            bits &= (1 << held) - 1;
        }
    }
    Some(bytes)
}

fn sextet(digit: u8) -> Option<u32> {
    let value = match digit {
        b'A'..=b'Z' => digit - b'A',
        b'a'..=b'z' => digit - b'a' + 26,
        b'0'..=b'9' => digit - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}
