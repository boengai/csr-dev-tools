//! Image Color Picker's logic, `main`'s `src/utils/color-picker.ts` and the
//! pick handlers of `ImageColorPicker.tsx`: the pixel of the image under a
//! point, that pixel as a colour in HEX, RGB and HSL, and the colours picked
//! last, newest first. Colours go through `logic-color`, the crate that Color
//! Converter's are made by; what differs is the HSL, which the picker writes
//! with whole numbers.

mod palette;

use std::cmp::Ordering;

use logic_color::convert::rgb_to_hex;
use logic_color::format::format_rgb;
use logic_color::parse::Rgb;

pub use palette::{PALETTE_LIMIT, Palette, Swatch};

/// The largest image the Tool reads, in bytes of the file. `main` has no limit,
/// and the module holds the bytes of the file while the browser decodes it.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The most pixels an image may have, 128 million: the browser holds four bytes
/// of a canvas for each, and one image of 20 000 by 20 000 would take 1.6 GB.
pub const MAX_PIXELS: u64 = 128 * 1024 * 1024;

/// A colour written the three ways the Tool shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickedColor {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
}

/// `pixelToColor`: `#3b82f6`, `rgb(59, 130, 246)` and `hsl(217 91% 60%)`.
pub fn pixel_to_color(r: u8, g: u8, b: u8) -> PickedColor {
    let rgb = Rgb { r, g, b };
    PickedColor {
        hex: rgb_to_hex(rgb),
        rgb: format_rgb(rgb),
        hsl: hsl(rgb),
    }
}

/// `rgbToHsl`: each of the three is rounded, half up, from the exact value.
/// It is not `logic-color`'s `rgb_to_hsl`, which takes the hue by other steps
/// that come to the same number but for the last bit, and that bit is what
/// the rounding of a hue that ends in one half goes by: 198, 171, 158 is
/// `hsl(19 …)` here, as on `main`, and `hsl(20 …)` there.
fn hsl(rgb: Rgb) -> String {
    let (r, g, b) = (
        f64::from(rgb.r) / 255.0,
        f64::from(rgb.g) / 255.0,
        f64::from(rgb.b) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    // The channels are compared as bytes: their floats are equal exactly when
    // the bytes are.
    let top = rgb.r.max(rgb.g).max(rgb.b);
    let lightness = f64::midpoint(max, min);
    let (mut hue, mut saturation) = (0.0, 0.0);
    if top != rgb.r.min(rgb.g).min(rgb.b) {
        let spread = max - min;
        // Above one half the sum is taken from two, and at one half the two
        // give the same whole number for every colour, so the case is not a boundary.
        saturation = match lightness.total_cmp(&0.5) {
            Ordering::Greater => spread / (2.0 - max - min),
            Ordering::Less | Ordering::Equal => spread / (max + min),
        };
        // The first of red, green and blue that is the largest.
        hue = if top == rgb.r {
            (g - b) / spread + if g < b { 6.0 } else { 0.0 }
        } else if top == rgb.g {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        } / 6.0;
    }
    format!(
        "hsl({} {}% {}%)",
        (hue * 360.0).round(),
        (saturation * 100.0).round(),
        (lightness * 100.0).round()
    )
}

/// Whether a file is an image, by its type: `file.type.startsWith('image/')`,
/// which `main` asks before it reads a file, and which is case sensitive.
pub fn is_image(mime_type: &str) -> bool {
    mime_type.starts_with("image/")
}

/// Whether a file of `size` bytes is one to read: not larger than [`MAX_FILE_BYTES`].
pub fn can_read(size: u64) -> bool {
    size <= MAX_FILE_BYTES
}

/// What the pixels of a read are: `getImageData`'s `[r = 0, g = 0, b = 0]`, so
/// a read that gave less than three bytes is black, and the alpha is not used.
pub fn color_of(rgba: &[u8]) -> PickedColor {
    let channel = |index: usize| rgba.get(index).copied().unwrap_or(0);
    pixel_to_color(channel(0), channel(1), channel(2))
}

/// Whether an image of this size has any pixels. An SVG with no size of its
/// own may have none, and then there is nothing to read.
pub fn has_pixels(width: u32, height: u32) -> bool {
    width > 0 && height > 0
}

/// Whether an image of this size is one to draw: not more than [`MAX_PIXELS`].
pub fn can_draw(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// The most pixels the Tool's canvas holds, 2^24, and the longest side it has,
/// 16,384: iOS Safari draws nothing on a canvas of more or longer, and says
/// nothing (`docs/adr/0025`).
pub const MAX_CANVAS_PIXELS: u64 = 16_777_216;
pub const MAX_CANVAS_SIDE: u32 = 16_384;

/// The size of the canvas an image is drawn on: its own, or when it is larger
/// than a canvas safely holds, the same shape scaled down to hold no more, so
/// that a pixel is read from a drawing and never from a blank canvas. A colour
/// of such an image is that of the scaled pixel.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the sides are below 2^32 and the pixel counts below 2^53, the scale only needs to be near, and the scaled sides are rounded down from sides no larger than their own"
)]
pub fn canvas_size(width: u32, height: u32) -> (u32, u32) {
    let pixels = u64::from(width) * u64::from(height);
    if pixels <= MAX_CANVAS_PIXELS && width.max(height) <= MAX_CANVAS_SIDE {
        return (width, height);
    }
    let by_pixels = (MAX_CANVAS_PIXELS as f64 / pixels as f64).sqrt();
    let by_side = f64::from(MAX_CANVAS_SIDE) / f64::from(width.max(height));
    let scale = by_pixels.min(by_side);
    let side = |side: u32| ((f64::from(side) * scale).floor() as u32).max(1);
    (side(width), side(height))
}

/// `readCanvasColorAt`'s pixel: where a point on the image as it is shown, from
/// the top left of the shown image, is in the image's own pixels. The image is
/// shown scaled to `shown` (width, height), so the point is scaled back and
/// floored, and kept inside the image. A shown size of no area is `None`.
pub fn pixel_under(point: (f64, f64), shown: (f64, f64), image: (u32, u32)) -> Option<(u32, u32)> {
    let (width, height) = image;
    if width == 0 || height == 0 || !(shown.0 > 0.0 && shown.1 > 0.0) {
        return None;
    }
    let scale_x = f64::from(width) / shown.0;
    let scale_y = f64::from(height) / shown.1;
    Some((
        pixel(point.0 * scale_x, width),
        pixel(point.1 * scale_y, height),
    ))
}

/// The pixel of a row or column of `size` that a position falls in, which is
/// the first or the last when it is outside.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the cast saturates, so a position below 0 is 0 and one beyond u32 is the largest, and both are then kept inside the image"
)]
fn pixel(position: f64, size: u32) -> u32 {
    (position.floor() as u32).min(size - 1)
}

#[cfg(test)]
mod tests;
