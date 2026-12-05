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
    let mut rest = text.bytes();
    let mut decoded = Vec::with_capacity(text.len());
    while let Some(byte) = rest.next() {
        let mut ahead = rest.clone();
        let pair = if byte == b'%' {
            hex_pair(ahead.next(), ahead.next())
        } else {
            None
        };
        if let Some(value) = pair {
            decoded.push(value);
            rest = ahead;
        } else {
            decoded.push(byte);
        }
    }
    decoded
}

/// The byte of two hex digits.
fn hex_pair(high: Option<u8>, low: Option<u8>) -> Option<u8> {
    let high = char::from(high?).to_digit(16)?;
    let low = char::from(low?).to_digit(16)?;
    u8::try_from(high * 16 + low).ok()
}
