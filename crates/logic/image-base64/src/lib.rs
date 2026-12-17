//! Image to Base64's text, `main`'s `imageFileToBase64` of
//! `src/utils/image-base64.ts` and `formatBase64Size`, and `formatFileSize` of
//! `src/utils/file.ts`.
//!
//! `imageFileToBase64` reads the file as a data URI (`FileReader`), so the Base64
//! is the file's bytes in the standard alphabet, padded, behind `data:<type>;base64,`.
//! The `<img>` tag names the image's own size and the file's name, with its
//! `& < > " '` written as entities.

/// The standard alphabet, in the order of its values.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The bytes in Base64, padded with `=`: what `readAsDataURL` writes after the
/// comma.
pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let [a, b, c] = std::array::from_fn(|at| group.get(at).copied().unwrap_or(0));
        let bits = u32::from_be_bytes([0, a, b, c]);
        // A group of n bytes fills n + 1 of its four characters.
        for at in 0..4 {
            text.push(if at <= group.len() {
                char::from(ALPHABET[((bits >> (18 - 6 * at)) & 0x3f) as usize])
            } else {
                '='
            });
        }
    }
    text
}

/// `data:<type>;base64,<Base64>`, as `readAsDataURL` writes it.
pub fn data_uri(mime_type: &str, base64: &str) -> String {
    format!("data:{mime_type};base64,{base64}")
}

/// The `<img>` tag the Tool offers: the data URI, the file's name and the
/// image's own size.
pub fn html_tag(data_uri: &str, file_name: &str, width: u32, height: u32) -> String {
    let alt = escape(file_name);
    format!("<img src=\"{data_uri}\" alt=\"{alt}\" width=\"{width}\" height=\"{height}\" />")
}

/// `&`, `<`, `>`, `"` and `'` as entities, as `main` writes the name.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

const KB: u64 = 1024;
const MB: u64 = 1024 * 1024;

/// `formatFileSize`: bytes under 1 KB as they are, then KB, then MB, each with
/// one decimal.
pub fn format_file_size(bytes: u64) -> String {
    if bytes < KB {
        format!("{bytes} B")
    } else {
        sized(bytes)
    }
}

/// `formatBase64Size`: the length of the Base64 in characters under 1 KB, then
/// KB, then MB, each with one decimal.
pub fn format_base64_size(length: usize) -> String {
    let length = length as u64;
    if length < KB {
        format!("{length} chars")
    } else {
        sized(length)
    }
}

/// A count of 1 KB or more in KB, or in MB from 1 MB.
fn sized(count: u64) -> String {
    if count < MB {
        one_decimal(count, KB, "KB")
    } else {
        one_decimal(count, MB, "MB")
    }
}

/// `(count / per).toFixed(1)` and the unit. `toFixed` takes the larger of two
/// equally near numbers, so a tie rounds up, where Rust's `{:.1}` rounds it to
/// even: 1.25 is "1.3". `count` and `per` are exact in a double, so the tie is
/// real, and the whole-number division below finds it.
fn one_decimal(count: u64, per: u64, unit: &str) -> String {
    let tenths = (u128::from(count) * 10 + u128::from(per) / 2) / u128::from(per);
    format!("{}.{} {unit}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
