//! The bytes of a `data:` URL, for Download. The preview needs no decode: the
//! browser reads the URL itself.

/// The type and the bytes of `url`, `data:<type>[;<parameter>…][;base64],<data>`,
/// or `None` when it is not one the browser would take as a file: no `data:`,
/// no comma, or data that is not valid for its encoding. Without `;base64` the
/// data is percent-encoded, as `data:image/svg+xml,%3Csvg%3E` is.
pub(super) fn decode(url: &str) -> Option<(String, Vec<u8>)> {
    let (head, data) = url.strip_prefix("data:")?.split_once(',')?;
    let mut parts = head.split(';');
    let mime_type = parts.next().unwrap_or_default().trim();
    let base64 = parts.any(|part| part.trim().eq_ignore_ascii_case("base64"));
    let bytes = if base64 {
        base64_bytes(data)?
    } else {
        percent_bytes(data)?
    };
    // A URL with no type is `text/plain` for the browser, which names no file.
    let mime_type = if mime_type.is_empty() {
        "application/octet-stream"
    } else {
        mime_type
    };
    Some((mime_type.to_owned(), bytes))
}

/// Standard base64, as `atob` reads it: white space is skipped and padding is
/// optional, but a character outside the alphabet, data after the padding, or
/// one sextet left over is not base64.
fn base64_bytes(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut held) = (0_u32, 0_u32);
    let mut padded = false;
    for byte in text.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if byte == b'=' {
            padded = true;
            continue;
        }
        let sextet = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        if padded {
            return None;
        }
        // At most 12 bits are in play: a sextet on top of up to 6 held.
        bits = ((bits << 6) | u32::from(sextet)) & 0xFFF;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from((bits >> held) & 0xFF).ok()?);
        }
    }
    // Six bits held is one sextet short of a byte: a lone character.
    (held != 6).then_some(bytes)
}

/// `decodeURIComponent` over the bytes of `text`: `%XX` is a byte, and a `%`
/// that is not followed by two hex digits is not percent-encoding.
fn percent_bytes(text: &str) -> Option<Vec<u8>> {
    let raw = text.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut at = 0;
    while let Some(&byte) = raw.get(at) {
        if byte == b'%' {
            let hex = text.get(at + 1..at + 3)?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            bytes.push(byte);
            at += 1;
        }
    }
    Some(bytes)
}
