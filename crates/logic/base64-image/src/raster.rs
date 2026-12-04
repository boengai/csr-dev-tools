//! The raster formats `main`'s browser loads, found by their first bytes as the
//! browser finds them, whatever type the data URI gives.

use crate::{bmp, gif, jpeg, png, webp};

/// The most pixels the browser decodes: it makes four bytes of each in a buffer
/// that an `int` indexes, so 23170 by 23170 loads and 23171 by 23171 does not.
const MAX_PIXELS: u64 = (1 << 29) - 1;

/// The size of a PNG, JPEG, GIF, WebP or BMP, or `None` for anything else, for a
/// header that is cut short or that the browser refuses, and for a size of no
/// pixel or of more than it decodes.
pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let (width, height) = if bytes.starts_with(&png::SIGNATURE) {
        png::dimensions(bytes)?
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        jpeg::dimensions(bytes)?
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        gif::dimensions(bytes)?
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        webp::dimensions(bytes)?
    } else if bytes.starts_with(b"BM") {
        bmp::dimensions(bytes)?
    } else {
        return None;
    };
    let pixels = u64::from(width) * u64::from(height);
    (pixels > 0 && pixels <= MAX_PIXELS).then_some((width, height))
}
