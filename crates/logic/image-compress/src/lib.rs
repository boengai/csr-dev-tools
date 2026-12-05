//! Image Compressor's numbers and words, `main`'s `ImageCompressor.tsx`: the
//! quality control's value, the scale the browser's encoder is given, the
//! saving said under the result, and the name the download is given. The
//! pixels are the browser's own (`platform::image`), as on `main`.
//!
//! `main` bounds nothing of the image, and leaves what the browser cannot
//! draw to a canvas that comes back empty. This port bounds the pixels it
//! asks a canvas for ([`within_limit`]).

/// The most pixels a canvas is asked for: `main`'s `MAX_SOURCE_PIXELS`, the
/// size above which its image pipeline stops buffering an image (about 67
/// megapixels, a 270 MB canvas). A decompression bomb is refused before any
/// canvas is made.
pub const MAX_PIXELS: u64 = 1 << 26;

/// The quality the control starts at, `main`'s `INITIAL_CONTROLS`.
pub const INITIAL_QUALITY: f64 = 80.0;

/// The range of the control, `main`'s `min` and `max`.
pub const MIN_QUALITY: f64 = 1.0;
pub const MAX_QUALITY: f64 = 100.0;

/// Whether an image of this size is one to draw on a canvas.
pub fn within_limit(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// The control's value for the text its slider or number box gives, as `main`'s
/// `Number(val)`: an empty box is 0, and a lone minus is not a number. The
/// number box gives only whole numbers, an empty box or a minus.
pub fn quality_from_text(text: &str) -> f64 {
    let text = text.trim();
    if text.is_empty() {
        0.0
    } else {
        text.parse().unwrap_or(f64::NAN)
    }
}

/// What the quality is written as, in the label and the control: JavaScript
/// writes a whole number bare, and a number that is not one as `NaN`.
pub fn quality_text(quality: f64) -> String {
    format!("{quality}")
}

/// The quality the encoder is given, `main`'s `quality / 100`. The browser's
/// encoder takes 0 to 1, and `platform::image` holds it there.
pub fn encoder_quality(quality: f64) -> f64 {
    quality / 100.0
}

/// How much smaller the result is, in whole percent, when it is smaller:
/// `main`'s `Math.round((1 - result / source) * 100)`, shown only above 0. A
/// result that is no smaller, or a source of no size, is `None`: "No reduction".
pub fn percent_smaller(source_size: u64, result_size: u64) -> Option<u32> {
    // The same float arithmetic as `main`, so a tie rounds as it does.
    let percent = (1.0 - as_number(result_size) / as_number(source_size)) * 100.0;
    // `Math.round` rounds a tie up, as `f64::round` does not for a negative one.
    let rounded = (percent + 0.5).floor();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "`rounded` is a whole number from 1 to 100 here, or NaN, which the test leaves out"
    )]
    (rounded > 0.0).then_some(rounded as u32)
}

/// A size as the number `main` holds it in.
#[expect(
    clippy::cast_precision_loss,
    reason = "a file's size is far below 2^53, where a number holds every whole number"
)]
fn as_number(size: u64) -> f64 {
    size as f64
}

/// The name the download is given, `main`'s `getDownloadFilename`:
/// `compressed-` and the source's name without its last extension, then `webp`
/// for a WebP result and `jpg` for any other type. A name that ends in a dot has
/// no extension, as in `/\.[^.]+$/`.
pub fn download_name(source_name: &str, result_type: &str) -> String {
    let stem = match source_name.rsplit_once('.') {
        Some((stem, extension)) if !extension.is_empty() => stem,
        _ => source_name,
    };
    let extension = if result_type == "image/webp" {
        "webp"
    } else {
        "jpg"
    };
    format!("compressed-{stem}.{extension}")
}

#[cfg(test)]
mod tests;
