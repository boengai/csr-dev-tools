//! Data URI Generator's text, `main`'s `src/utils/data-uri.ts` and the
//! `getMimeExtension` and `parseDataUrlToBlob` that `DataUriGenerator.tsx` and
//! `src/utils/file.ts` add to it.
//!
//! A file is read as a data URI by `FileReader`, so its Base64 is the file's
//! bytes behind `data:<type>;base64,` (an empty type is
//! `application/octet-stream`). A data URI is read back by a pattern, not by
//! the rules of the URL: `data:<type>;<encoding>,<data>`, with the data on one
//! line. The file it decodes to is what `fetch` of the URI answers.

use std::fmt;

use logic_base64_codec::atob;
use logic_image_base64::{data_uri, encode};

/// A file over this many bytes comes with the notice.
pub const SIZE_WARNING_THRESHOLD: u64 = 30 * 1024;

/// The largest file that is read, 64 MiB. `FileReader` gives up on a file whose
/// data URI is longer than a JavaScript string can be (about 400 MB) and `main`
/// says "Failed to read file". Here the page draws the URI four times (the
/// preview and three outputs), and the browser gives up on the one string that
/// Dioxus makes of them, which is as long as a JavaScript string can be: at
/// 100 MiB it fails to render. A wasm module also holds the file, so the
/// refusal comes sooner, and before the file is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The type a file with none is read as.
const UNTYPED: &str = "application/octet-stream";

/// Whether a file of `size` bytes is one to read.
pub fn can_read(size: u64) -> bool {
    size <= MAX_FILE_BYTES
}

/// `isImageMimeType`.
pub fn is_image_mime_type(mime_type: &str) -> bool {
    mime_type.starts_with("image/")
}

/// `isCssCompatibleMimeType`: the types a CSS `url()` takes.
pub fn is_css_compatible_mime_type(mime_type: &str) -> bool {
    is_image_mime_type(mime_type)
        || mime_type.starts_with("font/")
        || mime_type == "application/font-woff"
        || mime_type == "application/font-woff2"
}

/// `isValidDataUri`: `/^data:[^;]+;[^,]+,.+$/`.
pub fn is_valid_data_uri(value: &str) -> bool {
    split(value).is_some_and(|(_, _, data)| !data.is_empty())
}

/// A file read as a data URI, `main`'s `DataUriEncodeResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded {
    pub css_url: Option<String>,
    pub data_uri: String,
    /// The data URI's length in characters.
    pub encoded_size: u64,
    pub file_name: String,
    pub html_img_tag: Option<String>,
    pub is_image: bool,
    pub is_large_file: bool,
    pub mime_type: String,
    pub original_size: u64,
}

/// `fileToDataUri`: the file named `file_name`, of the type the browser gave it
/// (`file_type`, empty when it knows none) and these bytes. The `<img>` tag is
/// for an image and the CSS `url()` for an image or a font, and the name is
/// written in the tag with `& < > " '` as entities.
pub fn encode_file(file_name: &str, file_type: &str, bytes: &[u8]) -> Encoded {
    let mime_type = if file_type.is_empty() {
        UNTYPED
    } else {
        file_type
    };
    let data_uri = data_uri(mime_type, &encode(bytes));
    let is_image = is_image_mime_type(mime_type);
    let safe_name = file_name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;");
    let original_size = bytes.len() as u64;
    Encoded {
        css_url: is_css_compatible_mime_type(mime_type).then(|| format!("url('{data_uri}')")),
        encoded_size: data_uri.len() as u64,
        file_name: file_name.to_owned(),
        html_img_tag: is_image.then(|| format!("<img src=\"{data_uri}\" alt=\"{safe_name}\" />")),
        is_image,
        is_large_file: original_size > SIZE_WARNING_THRESHOLD,
        mime_type: mime_type.to_owned(),
        original_size,
        data_uri,
    }
}

/// A data URI read back, `main`'s `DataUriDecodeResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded {
    pub data: String,
    /// The size of the file the data is, from its length alone: the data is
    /// not decoded, so a data URI that is not Base64 still has a size.
    pub decoded_size: u64,
    pub encoding: String,
    pub is_image: bool,
    pub mime_type: String,
    /// The URI itself, for an image only: only an image is shown.
    pub preview_uri: Option<String>,
}

/// What `main` throws for text that is not a data URI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidDataUri;

impl fmt::Display for InvalidDataUri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid data URI format")
    }
}

impl std::error::Error for InvalidDataUri {}

/// `parseDataUri`: `/^data:([^;]+);([^,]+),(.*)$/`, so the type ends at the
/// first `;`, the encoding at the first `,`, and the data is the rest, which
/// must be one line.
pub fn parse_data_uri(uri: &str) -> Result<Decoded, InvalidDataUri> {
    let (mime_type, encoding, data) = split(uri).ok_or(InvalidDataUri)?;
    let length = data.encode_utf16().count() as u64;
    let decoded_size = if encoding == "base64" {
        let padding = if data.ends_with("==") {
            2
        } else {
            u64::from(data.ends_with('='))
        };
        (length * 3).div_ceil(4).saturating_sub(padding)
    } else {
        length
    };
    let is_image = is_image_mime_type(mime_type);
    Ok(Decoded {
        data: data.to_owned(),
        decoded_size,
        encoding: encoding.to_owned(),
        is_image,
        mime_type: mime_type.to_owned(),
        preview_uri: is_image.then(|| uri.to_owned()),
    })
}

/// The type, the encoding and the data of a data URI, which none but the data
/// may leave empty and which may not break a line (`.` does not match one).
fn split(uri: &str) -> Option<(&str, &str, &str)> {
    let (mime_type, rest) = uri.strip_prefix("data:")?.split_once(';')?;
    let (encoding, data) = rest.split_once(',')?;
    let one_line = !data.contains(['\n', '\r', '\u{2028}', '\u{2029}']);
    (!mime_type.is_empty() && !encoding.is_empty() && one_line)
        .then_some((mime_type, encoding, data))
}

/// `String.prototype.trim`: white space is what JavaScript's `\s` matches,
/// which has the byte order mark and not the next line (U+0085) that Rust's
/// `trim` has.
pub fn trim(text: &str) -> &str {
    text.trim_matches(|letter: char| {
        matches!(
            letter,
            '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

/// `getMimeExtension`: the subtype, with `svg+xml`, `javascript` and `plain`
/// as `svg`, `js` and `txt`, and `bin` for a type with no subtype.
pub fn extension(mime_type: &str) -> &str {
    match mime_type.split('/').nth(1).unwrap_or("bin") {
        "svg+xml" => "svg",
        "javascript" => "js",
        "plain" => "txt",
        other => other,
    }
}

/// `parseDataUrlToBlob`: the bytes `fetch` of the URI answers, or `None` when
/// it fails. The URL parser drops tabs and line breaks, trims the ends, reads the
/// scheme in either case and ends the URL at a `#`, so a `,` after it is no
/// separator. The first `,` ends the head, whichever `;` came before it. A head
/// that ends in `;base64` makes the data Base64, which `atob` forgives its
/// spaces; anything else is percent-decoded. Of the head only spaces are
/// trimmed: the URL writes any other control character in it as `%XX`.
pub fn file_bytes(uri: &str) -> Option<Vec<u8>> {
    let url: String = uri
        .trim_matches(|letter: char| letter <= ' ')
        .chars()
        .filter(|letter| !matches!(letter, '\t' | '\n' | '\r'))
        .collect();
    // The scheme is in either case.
    let rest = url
        .get(..5)
        .filter(|scheme| scheme.eq_ignore_ascii_case("data:"))
        .and_then(|_| url.get(5..))?;
    let without_fragment = rest.split('#').next().unwrap_or_default();
    let (head, body) = without_fragment.split_once(',')?;
    let bytes = percent_decoded(body);
    let head = head.trim_matches(' ').to_ascii_lowercase();
    let is_base64 = head
        .strip_suffix("base64")
        .is_some_and(|rest| rest.trim_end_matches(' ').ends_with(';'));
    if is_base64 {
        // The bytes as text, one character each, as the URL standard reads them.
        let text: String = bytes.iter().map(|&byte| char::from(byte)).collect();
        atob(&text).ok()
    } else {
        Some(bytes)
    }
}

/// `percent-decode`: each `%` and two hex digits as the byte, the rest as it
/// was.
pub fn percent_decoded(text: &str) -> Vec<u8> {
    let mut bytes = text.bytes();
    let mut decoded = Vec::with_capacity(text.len());
    while let Some(byte) = bytes.next() {
        let mut ahead = bytes.clone();
        let pair = if byte == b'%' {
            hex_pair(ahead.next(), ahead.next())
        } else {
            None
        };
        if let Some(value) = pair {
            decoded.push(value);
            bytes = ahead;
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

#[cfg(test)]
mod tests;
