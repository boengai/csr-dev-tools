//! The size of the canvas and the part of the image drawn on it: `main`'s
//! `processImage` (the limits of a fit) and `calculateDimensions` (an exact
//! size, with or without a crop).

use logic_image_compress::within_limit;
use logic_resample::Rect;

use crate::Mode;

/// Why there is no file when the box cannot be made, `main`'s message for an
/// aspect ratio that rounds to nothing.
pub const ASPECT_RATIO: &str = "Invalid target aspect ratio: width cannot be zero";

/// Why there is no file when the canvas would hold more pixels than a page
/// will ask the browser for (2^26, `main`'s own buffering limit), or has a side
/// longer than a canvas can have (65,535): `main` bounds nothing, and a box of a
/// million pixels each way is no image.
pub const TOO_LARGE: &str = "Image is too large to resize";

/// The canvas the file is made on and the part of the image drawn over all of
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The canvas's width and height in pixels, which are the file's.
    pub canvas: (u32, u32),
    /// The part of the image drawn, in the image's own pixels. It is the whole
    /// image unless the mode is a crop.
    pub source: Rect,
}

/// The layout for an image of `source` pixels under the mode and the sizes the
/// boxes hold. A side the box leaves blank is none.
pub fn layout(
    mode: Mode,
    source: (u32, u32),
    width: Option<f64>,
    height: Option<f64>,
) -> Result<Layout, &'static str> {
    let (source_width, source_height) = (f64::from(source.0), f64::from(source.1));
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: source_width,
        height: source_height,
    };
    let (target_width, target_height) = if mode == Mode::Fit {
        fit(source_width, source_height, width, height)
    } else {
        (width.unwrap_or(1.0), height.unwrap_or(1.0))
    };
    let part = if mode == Mode::Cover {
        cover(source_width, source_height, target_width, target_height)?
    } else {
        whole
    };
    let canvas = match (pixels(target_width), pixels(target_height)) {
        (Some(wide), Some(high)) if within_limit(wide, high) => (wide, high),
        _ => return Err(TOO_LARGE),
    };
    Ok(Layout {
        canvas,
        source: part,
    })
}

/// The most pixels along a side of a canvas, which desktop browsers allow
/// (`canvas.ts` says so): a longer side is a canvas the browser would refuse,
/// after a resample that builds a filter entry for each pixel of it.
const MAX_SIDE: f64 = 65_535.0;

/// A whole number of pixels a canvas can be along a side, or none.
fn pixels(value: f64) -> Option<u32> {
    if !(1.0..=MAX_SIDE).contains(&value) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is between 1 and 65,535"
    )]
    Some(value as u32)
}

/// `processImage`'s limits: the image's own size, scaled down to fit inside the
/// sides given, never up.
fn fit(
    source_width: f64,
    source_height: f64,
    width: Option<f64>,
    height: Option<f64>,
) -> (f64, f64) {
    if width.is_none() && height.is_none() {
        return (source_width, source_height);
    }
    // A side that is not smaller is not enlarged: a scale above 1 is 1.
    let scale = (width.unwrap_or(f64::INFINITY) / source_width)
        .min(height.unwrap_or(f64::INFINITY) / source_height)
        .min(1.0);
    (
        (source_width * scale).round().max(1.0),
        (source_height * scale).round().max(1.0),
    )
}

/// `calculateDimensions`' `cover`: the largest centred part of the image with
/// the box's aspect ratio. Only the axis that is too long for that ratio is
/// cut.
fn cover(
    source_width: f64,
    source_height: f64,
    target_width: f64,
    target_height: f64,
) -> Result<Rect, &'static str> {
    let source_ratio = source_width / source_height;
    let target_ratio = target_width / target_height;
    if target_ratio.abs() < f64::EPSILON {
        return Err(ASPECT_RATIO);
    }
    let mut part = Rect {
        x: 0.0,
        y: 0.0,
        width: source_width,
        height: source_height,
    };
    if source_ratio > target_ratio {
        part.width = source_width.min(source_height * target_ratio);
        part.x = (source_width - part.width) / 2.0;
    } else {
        // `min`: float error must not push the crop past the image when the
        // shapes match.
        part.height = source_height.min(source_width / target_ratio);
        part.y = (source_height - part.height) / 2.0;
    }
    Ok(part)
}
