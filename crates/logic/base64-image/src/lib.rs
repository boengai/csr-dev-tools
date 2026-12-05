//! Base64 to Image's text, `main`'s `base64ToImageInfo` of
//! `src/utils/image-base64.ts` and the caption `Base64ToImage.tsx` makes of it.
//!
//! `main` hands the text to `fetch` and the bytes to an `<img>`, and reads the
//! image's size from the element. Here the bytes are read as `fetch` reads a data
//! URI (`data.rs`) and the size comes from the image's own header, as the
//! browser reads it before it draws a pixel ([`dimensions`]): an image that the
//! browser would not load is not one here, and no pixel is ever decoded, so a
//! header that claims a huge image costs nothing.
//!
//! Nothing in the text is read as markup. The data URI is the text as it was
//! typed (or `data:image/<format>;base64,` and the text), for an `<img>` to load.

mod bmp;
mod bytes;
mod data;
mod dims;
mod exif;
mod gif;
mod jpeg;
mod png;
mod raster;
mod svg;
mod webp;
mod xml;

use logic_data_uri::trim;
use logic_image_base64::format_file_size;

pub use self::dims::dimensions;

/// The longest text that is read, 16 MiB. `main` has no limit, and the page
/// holds the text, the bytes it decodes to and the data URI the image is drawn
/// from, so a text this long is refused before any of it is read.
pub const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;

/// The reason `main`'s Tool shows for every failure: `fetch` that fails, an image
/// that does not load, and here also a text that is too long.
pub const INVALID: &str = "Invalid Base64 image data";

/// What `base64ToImageInfo` answers, `main`'s `Base64ImageInfo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base64Image {
    pub data_uri: String,
    /// `ceil(length * 3 / 4)` of the Base64, the part of the text that `main`
    /// takes for it.
    pub estimated_size: u64,
    /// The type of the data URI, `svg+xml` as `svg`, in the case it was written.
    pub format: String,
    pub width: u32,
    pub height: u32,
}

impl Base64Image {
    /// `Base64ToImage.tsx`'s `alt`, which is also its notice:
    /// "16×16 PNG image, about 1.2 KB".
    pub fn caption(&self) -> String {
        format!(
            "{}\u{d7}{} {} image, about {}",
            self.width,
            self.height,
            self.format.to_uppercase(),
            format_file_size(self.estimated_size)
        )
    }

    /// `Base64ToImage.tsx`'s `filename`.
    pub fn filename(&self) -> String {
        format!("image.{}", self.format)
    }
}

/// `base64ToImageInfo(source.trim())`, or `None` where `main` fails.
pub fn base64_to_image_info(source: &str) -> Option<Base64Image> {
    read(source, MAX_SOURCE_BYTES)
}

/// [`base64_to_image_info`] for a text of at most `limit` bytes once trimmed.
fn read(source: &str, limit: usize) -> Option<Base64Image> {
    let input = trim(source);
    if input.len() > limit {
        return None;
    }
    let (data_uri, base64_only) = if input.starts_with("data:") {
        // `input.split(',')[1]`: what is between the first comma and the next.
        (
            input.to_owned(),
            input.split(',').nth(1).unwrap_or_default(),
        )
    } else {
        let format = detect_format(input).unwrap_or("png");
        (format!("data:image/{format};base64,{input}"), input)
    };
    let estimated_size = (base64_only.encode_utf16().count() as u64 * 3).div_ceil(4);
    let (bytes, svg) = data::read(&data_uri)?;
    let (width, height) = dimensions(&bytes, svg)?;
    let raw = declared_format(&data_uri)
        .or_else(|| detect_format(base64_only))
        .unwrap_or("unknown");
    let format = if raw == "svg+xml" { "svg" } else { raw }.to_owned();
    Some(Base64Image {
        data_uri,
        estimated_size,
        format,
        width,
        height,
    })
}

/// The leading characters of the Base64 of each format's first bytes, and the
/// type `main` gives it.
const MAGIC: [(&str, &str); 7] = [
    ("png", "iVBOR"),
    ("jpeg", "/9j/"),
    ("gif", "R0lGO"),
    ("webp", "UklGR"),
    ("bmp", "Qk"),
    ("svg+xml", "PHN2Z"),
    ("svg+xml", "PD94b"),
];

/// `detectFormatFromBase64`.
pub fn detect_format(base64: &str) -> Option<&'static str> {
    MAGIC
        .iter()
        .find(|(_, prefix)| base64.starts_with(prefix))
        .map(|(format, _)| *format)
}

/// `dataUri.match(/^data:image\/([^;]+);/)?.[1]`.
fn declared_format(data_uri: &str) -> Option<&str> {
    let (format, _) = data_uri.strip_prefix("data:image/")?.split_once(';')?;
    (!format.is_empty()).then_some(format)
}

#[cfg(test)]
mod tests;
