//! The bytes of a `data:` URL, for Download. The preview needs no decode: the
//! browser reads the URL itself.

/// The type and the bytes of `url`, `data:<type>[;<parameter>…][;base64],<data>`,
/// or `None` when it is not one the browser would take as a file: no `data:`,
/// no comma, or data that is not valid for its encoding. A fragment (`#…`) is
/// not data. The data is percent-decoded first, as the browser does, so
/// `data:image/svg+xml,%3Csvg%3E` is its bytes, and so is a base64 payload
/// whose padding is written `%3D`.
pub(super) fn decode(url: &str) -> Option<(String, Vec<u8>)> {
    let url = url.split_once('#').map_or(url, |(url, _fragment)| url);
    let (head, data) = url.strip_prefix("data:")?.split_once(',')?;
    let mut parts = head.split(';');
    let mime_type = parts.next().unwrap_or_default().trim();
    let base64 = parts.any(|part| part.trim().eq_ignore_ascii_case("base64"));
    let bytes = percent_bytes(data)?;
    let bytes = if base64 { base64_bytes(&bytes)? } else { bytes };
    // A URL with no type is `text/plain` for the browser, which names no file.
    let mime_type = if mime_type.is_empty() {
        "application/octet-stream"
    } else {
        mime_type
    };
    Some((mime_type.to_owned(), bytes))
}

/// Standard base64 as the browser's forgiving decoder reads it: white space is
/// skipped, and padding is optional, but when it is there it is one or two `=`
/// that bring the length to a multiple of four. A character outside the
/// alphabet, a stray `=`, or one sextet left over is not base64.
fn base64_bytes(text: &[u8]) -> Option<Vec<u8>> {
    let mut text: Vec<u8> = text
        .iter()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if text.len().is_multiple_of(4) {
        for _ in 0..2 {
            if text.last() == Some(&b'=') {
                text.pop();
            }
        }
    }
    if text.len() % 4 == 1 {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3 + 2);
    let (mut bits, mut held) = (0_u32, 0_u32);
    for byte in text {
        let sextet = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        // At most 12 bits are in play: a sextet on top of up to 6 held.
        bits = ((bits << 6) | u32::from(sextet)) & 0xFFF;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from((bits >> held) & 0xFF).ok()?);
        }
    }
    Some(bytes)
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
