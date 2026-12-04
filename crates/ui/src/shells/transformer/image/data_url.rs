//! The bytes of a `data:` URL, for Download. The preview needs no decode: the
//! browser reads the URL itself.

/// The type and the bytes of `url`, `data:<type>[;<parameter>…][;base64],<data>`,
/// or `None` when it is not one the browser would take as a file: no `data:`,
/// no comma, or data that is not valid base64 under `;base64`. It reads the URL
/// as the browser's parser does: tabs and line breaks are dropped, the scheme is
/// in any case, a fragment (`#…`) is not data, `;base64` counts only as the last
/// parameter, and the data is percent-decoded first (a `%` that is not followed
/// by two hex digits stays as it is), so `data:image/svg+xml,%3Csvg%3E` is its
/// bytes, and so is a base64 payload whose padding is written `%3D`.
pub(super) fn decode(url: &str) -> Option<(String, Vec<u8>)> {
    let url: String = url
        .chars()
        .filter(|char| !matches!(char, '\t' | '\n' | '\r'))
        .collect();
    let url = url.split_once('#').map_or(url.as_str(), |(url, _)| url);
    let rest = url
        .get(..5)
        .filter(|scheme| scheme.eq_ignore_ascii_case("data:"));
    let (head, data) = url.get(rest?.len()..)?.split_once(',')?;
    let head = head.trim_end();
    let mime_type = head.split(';').next().unwrap_or_default().trim();
    let base64 = head
        .rsplit_once(';')
        .is_some_and(|(_, last)| last.trim().eq_ignore_ascii_case("base64"));
    let bytes = percent_bytes(data);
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

/// The URL standard's percent-decode of `text`: `%XX` is a byte, and a `%` that
/// is not followed by two hex digits is a `%`.
fn percent_bytes(text: &str) -> Vec<u8> {
    let raw = text.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut at = 0;
    while let Some(&byte) = raw.get(at) {
        let hex = raw
            .get(at + 1..at + 3)
            .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit));
        match hex.and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()) {
            Some(decoded) if byte == b'%' => {
                bytes.push(decoded);
                at += 3;
            }
            _ => {
                bytes.push(byte);
                at += 1;
            }
        }
    }
    bytes
}
