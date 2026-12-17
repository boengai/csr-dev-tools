//! Image Cropper's numbers and words: `main`'s `utils/crop.ts` and the parts of
//! `ImageCropper.tsx` that are arithmetic. The pixels are the browser's own
//! (`platform::image`), as on `main`; the crop box is `ui`'s.
//!
//! The crop is held twice, as on `main`: in pixels of the image as it is shown
//! (`react-image-crop`'s `PixelCrop`, [`Rect`]) and in the file's own pixels
//! (`naturalCrop`, [`Region`]), which is what is cut out. Every number is
//! worked out in `f64` with JavaScript's rounding, so the same input gives the
//! same pixels as `main` does.
//!
//! `main` bounds nothing of the image. This port refuses a crop of more than
//! [`MAX_PIXELS`] pixels before a canvas is made.

mod name;
mod state;

pub use name::{download_name, output_format};
pub use state::{CropState, View};

/// The most pixels a canvas is asked for: `main`'s `MAX_SOURCE_PIXELS`, about 67
/// megapixels. A crop of a huge image is refused instead of asking the browser
/// for a canvas that size.
pub const MAX_PIXELS: u64 = 1 << 26;

/// A rectangle in pixels of the image as it is shown, from its top left corner,
/// `react-image-crop`'s `PixelCrop`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A rectangle in the file's own pixels, `main`'s `CropRegion`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

/// An aspect preset, `main`'s `ASPECT_RATIO_OPTIONS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aspect {
    #[default]
    Free,
    Wide,
    Standard,
    Square,
    Photo,
}

impl Aspect {
    /// The presets in the order the buttons show them.
    pub const ALL: [Self; 5] = [
        Self::Free,
        Self::Wide,
        Self::Standard,
        Self::Square,
        Self::Photo,
    ];

    /// The button's text.
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Wide => "16:9",
            Self::Standard => "4:3",
            Self::Square => "1:1",
            Self::Photo => "3:2",
        }
    }

    /// Width over height, or `None` for any, `getAspectRatio`.
    pub fn ratio(self) -> Option<f64> {
        match self {
            Self::Free => None,
            Self::Wide => Some(16.0 / 9.0),
            Self::Standard => Some(4.0 / 3.0),
            Self::Square => Some(1.0),
            Self::Photo => Some(3.0 / 2.0),
        }
    }
}

/// JavaScript's `Math.round`: halves go up, also below zero.
pub(crate) fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// `getDefaultCrop`: 80% of the image, centred, and for an aspect the largest
/// crop of that shape that fits in it. `width` and `height` are the image as
/// shown, whole pixels.
pub fn default_crop(width: u32, height: u32, aspect: Option<f64>) -> Rect {
    let (image_w, image_h) = (f64::from(width), f64::from(height));
    let crop_w = round(image_w * 0.8);
    let crop_h = aspect.map_or_else(|| round(image_h * 0.8), |ratio| round(crop_w / ratio));
    let height = crop_h.min(image_h);
    let wide = aspect.map_or(crop_w, |ratio| round(height * ratio));
    let width = wide.min(image_w);
    Rect {
        x: round((image_w - width) / 2.0),
        y: round((image_h - height) / 2.0),
        width,
        height,
    }
}

/// `scaleCropToNatural`: a crop of the image as shown, in the file's own pixels.
/// An image shown at no size has no crop.
pub fn scale_to_natural(crop: Rect, display: (u32, u32), natural: (u32, u32)) -> Region {
    if display.0 == 0 || display.1 == 0 {
        return Region {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
    }
    let scale_x = f64::from(natural.0) / f64::from(display.0);
    let scale_y = f64::from(natural.1) / f64::from(display.1);
    Region {
        x: whole(round(crop.x * scale_x)),
        y: whole(round(crop.y * scale_y)),
        width: whole(round(crop.width * scale_x)),
        height: whole(round(crop.height * scale_y)),
    }
}

/// A rounded number as the whole number it names. A crop is a pixel count: it
/// is finite, and far below `i64`'s range.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a crop of the image is a finite pixel count, far below i64's range, and `as` holds an `f64` that is not (NaN is 0) at the end of the range"
)]
fn whole(value: f64) -> i64 {
    value as i64
}

/// `clampCropRegion`: the crop held inside the image, at least a pixel big.
pub fn clamp_region(crop: Region, max_width: u32, max_height: u32) -> Region {
    let (max_w, max_h) = (i64::from(max_width), i64::from(max_height));
    let x = crop.x.min(max_w - 1).max(0);
    let y = crop.y.min(max_h - 1).max(0);
    Region {
        x,
        y,
        width: crop.width.min(max_w - x).max(1),
        height: crop.height.min(max_h - y).max(1),
    }
}

impl Region {
    /// Whether this many pixels may be asked of a canvas.
    pub fn within_limit(self) -> bool {
        u64::try_from(self.width)
            .ok()
            .zip(u64::try_from(self.height).ok())
            .is_some_and(|(width, height)| width.saturating_mul(height) <= MAX_PIXELS)
    }
}

#[cfg(test)]
mod tests;
