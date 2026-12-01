//! The decisions around a scaled draw that need no canvas: `planScaledDraw`,
//! `clipToImage` and `planReadTiles` in `src/utils/canvas.ts`. The canvas calls
//! (`drawImage`, `getImageData`, `putImageData`) stay with `platform::image`.

use crate::num::round;
use crate::pixels::{Rect, Size, byte_len};

/// Sources above this (~67 MP, a ~270 MB pixel buffer) reductions leave to `drawImage`.
const MAX_SOURCE_PIXELS: u64 = 1 << 26;

/// A point in canvas pixels. Whole numbers, but a double, as `platform`'s rects are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// How a scaled draw renders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScaledDrawPlan {
    /// Hand it to the browser's `drawImage`.
    DrawImage,
    /// Resample on the CPU to `size` and paint the result unscaled at `position`.
    Resample { position: Point, size: Size },
}

/// A source rect and its target after clipping the source to the image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClippedDraw {
    pub source: Rect,
    pub target: Rect,
}

fn is_finite(rect: Rect) -> bool {
    [rect.x, rect.y, rect.width, rect.height]
        .iter()
        .all(|n| n.is_finite())
}

fn is_usable(rect: Rect) -> bool {
    is_finite(rect) && rect.width > 0.0 && rect.height > 0.0
}

/// A rounded, positive length as a pixel count; `None` when it does not fit a `u32`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked against the u32 range first"
)]
fn pixels(length: f64) -> Option<u32> {
    (length <= f64::from(u32::MAX)).then_some(length as u32)
}

/// Decides how to render `source` → `target` from an image of size `natural`.
/// Any reduction (on either axis) is resampled; enlargements, 1:1 copies,
/// degenerate rects and sources too big to buffer stay with `drawImage`.
///
/// A target whose size is past `u32`, or whose RGBA bytes cannot be allocated
/// (2 GiB on `wasm32`), also stays with `drawImage`: React would try to
/// allocate it and throw.
pub fn plan_scaled_draw(source: Rect, target: Rect, natural: Size) -> ScaledDrawPlan {
    if !is_usable(source) || !is_usable(target) {
        return ScaledDrawPlan::DrawImage;
    }
    if u64::from(natural.width) * u64::from(natural.height) > MAX_SOURCE_PIXELS {
        return ScaledDrawPlan::DrawImage;
    }

    // Round the edges rather than the origin and the size, so centred content stays centred.
    let left = round(target.x);
    let top = round(target.y);
    let width = (round(target.x + target.width) - left).max(1.0);
    let height = (round(target.y + target.height) - top).max(1.0);
    if width >= source.width && height >= source.height {
        return ScaledDrawPlan::DrawImage;
    }

    match (pixels(width), pixels(height)) {
        (Some(width), Some(height)) if byte_len(width, height).is_some() => {
            ScaledDrawPlan::Resample {
                position: Point { x: left, y: top },
                size: Size { width, height },
            }
        }
        _ => ScaledDrawPlan::DrawImage,
    }
}

/// Clips `source` to the image and `target` in the same proportion, as
/// `drawImage` does with an overhanging source rect. `None` if nothing is left, or if a rect has a NaN or infinite field.
#[expect(
    clippy::float_cmp,
    reason = "an exact match means the source was already inside the image"
)]
pub fn clip_to_image(source: Rect, target: Rect, natural: Size) -> Option<ClippedDraw> {
    // React carries a NaN through to its geometry (`Math.max` keeps it); a rect with
    // no number to draw from has nothing to clip.
    if !is_finite(source) || !is_finite(target) {
        return None;
    }
    let x0 = source.x.max(0.0);
    let y0 = source.y.max(0.0);
    let x1 = f64::from(natural.width).min(source.x + source.width);
    let y1 = f64::from(natural.height).min(source.y + source.height);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    if x0 == source.x
        && y0 == source.y
        && x1 == source.x + source.width
        && y1 == source.y + source.height
    {
        return Some(ClippedDraw { source, target });
    }

    let scale_x = target.width / source.width;
    let scale_y = target.height / source.height;
    Some(ClippedDraw {
        source: Rect {
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
        },
        target: Rect {
            x: target.x + (x0 - source.x) * scale_x,
            y: target.y + (y0 - source.y) * scale_y,
            width: (x1 - x0) * scale_x,
            height: (y1 - y0) * scale_y,
        },
    })
}

/// A source is read 1:1 in tiles of at most 4096 × 4096 = 2^24 px: iOS Safari
/// refuses larger canvases (desktop browsers: 2^28 px, 65535 px per side) and
/// then silently draws nothing.
pub(crate) const TILE_SIDE: u32 = 4096;

/// A tile of an image, in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The tiles of [`plan_read_tiles`], one at a time, so that reading a huge image holds none.
pub(crate) fn tiles(natural: Size) -> impl Iterator<Item = Tile> {
    let step = TILE_SIDE as usize;
    (0..natural.height).step_by(step).flat_map(move |y| {
        (0..natural.width).step_by(step).map(move |x| Tile {
            x,
            y,
            width: TILE_SIDE.min(natural.width - x),
            height: TILE_SIDE.min(natural.height - y),
        })
    })
}

/// Tiles (row-major, at most 4096 square) that cover an image of size `natural` exactly once.
pub fn plan_read_tiles(natural: Size) -> Vec<Tile> {
    tiles(natural).collect()
}
