//! A data URI's bytes and whether it types them as SVG, as a browser's `fetch`
//! of the data URI answers them.
//!
//! Chromium ends the URL at a `#`, takes the head up to the first comma, and
//! reads what follows as `main` does with a Base64 head: `atob`'s forgiving
//! decoding of the percent-decoded text. Anything else is the percent-decoded
//! bytes as they are, with the tabs and line breaks the URL has: a browser
//! keeps them, as `logic-data-uri`'s reading (the URL standard's) does not.

use logic_base64_codec::atob;

/// The bytes of a data URI that starts with `data:`, and whether its type is
/// `image/svg+xml`, or `None` for a URI `fetch` rejects.
pub(crate) fn read(uri: &str) -> Option<(Vec<u8>, bool)> {
    let rest = uri.strip_prefix("data:")?;
    let without_fragment = rest.split('#').next().unwrap_or_default();
    let (head, body) = without_fragment.split_once(',')?;
    let head = head.trim_matches(' ').to_ascii_lowercase();
    let bytes = percent_decoded(body);
    let (kind, base64) = match head.strip_suffix("base64") {
        Some(before) if before.trim_end_matches(' ').ends_with(';') => (before, true),
        _ => (head.as_str(), false),
    };
    let essence = kind.split(';').next().unwrap_or_default();
    let svg = essence.trim_matches(' ') == "image/svg+xml";
    if base64 {
        // The bytes as text, one character each, as the URL standard reads them.
        let text: String = bytes.iter().map(|&byte| char::from(byte)).collect();
        return atob(&text).ok().map(|decoded| (decoded, svg));
    }
    Some((bytes, svg))
}

/// `percent-decode`: each `%` and two hex digits as the byte, the rest as it was.
fn percent_decoded(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let pair = bytes
            .get(at + 1..at + 3)
            .filter(|_| byte == b'%')
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .filter(|pair| pair.bytes().all(|digit| digit.is_ascii_hexdigit()))
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        if let Some(value) = pair {
            decoded.push(value);
            at += 3;
        } else {
            decoded.push(byte);
            at += 1;
        }
    }
    decoded
}
