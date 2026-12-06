//! `createScaledDrawer` of `main`'s `src/utils/canvas.ts` for one draw: a draw
//! that reduces is resampled on the CPU with Lanczos (`logic-resample`) and
//! painted 1:1, so it composites over what the canvas holds; one that does not
//! is left to the browser's `drawImage`. The decisions and the arithmetic are
//! `logic-resample`'s; the canvas calls are `platform::image`'s.
//!
//! The image is read whole, on the reduction, in tiles of at most 4096 square
//! (iOS Safari refuses a larger canvas).

use logic_image_resize::REDUCING_GAP;
use logic_resample::{
    PreparedPixels, Rect, ResampleOptions, ScaledDrawPlan, Size, clip_to_image, plan_read_tiles,
    plan_scaled_draw, read_image_pixels, resample_prepared,
};
use platform::image::{Canvas, Image, Pixels};

const UNREAD: &str = "Cannot read an empty image";

/// `drawImage(image, source…, target…)` with Pillow-quality reductions.
pub(crate) fn draw_scaled(
    canvas: &Canvas,
    image: &Image,
    source: Rect,
    target: Rect,
) -> Result<(), String> {
    let natural = Size {
        width: image.width(),
        height: image.height(),
    };
    // What overhangs the image is clipped, with the target in proportion.
    let Some(clipped) = clip_to_image(source, target, natural) else {
        return Ok(());
    };
    let (source, target) = (clipped.source, clipped.target);
    match plan_scaled_draw(source, target, natural) {
        ScaledDrawPlan::DrawImage => {
            let whole = source
                == Rect {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(natural.width),
                    height: f64::from(natural.height),
                };
            // A whole image is drawn with the 5-argument form: the 9-argument
            // one mis-maps an SVG that has only a `viewBox`.
            if whole {
                canvas.draw_image(image, to_platform(target))
            } else {
                canvas.draw_image_region(image, to_platform(source), to_platform(target))
            }
            .map_err(|error| error.to_string())
        }
        ScaledDrawPlan::Resample { position, size } => {
            let pixels = read(image, natural)?;
            let options = ResampleOptions {
                reducing_gap: Some(REDUCING_GAP),
                reduce_cache: None,
            };
            let reduced = resample_prepared(&pixels, source, size.width, size.height, options)
                .map_err(|error| error.to_string())?;
            let (width, height) = (reduced.width(), reduced.height());
            let reduced = Pixels::new(width, height, reduced.into_rgba())
                .ok_or("The resampled pixels are not four bytes each")?;
            canvas
                .draw_pixels(&reduced, position.x, position.y)
                .map_err(|error| error.to_string())
        }
    }
}

/// The whole image at full size, tile by tile through one scratch canvas.
fn read(image: &Image, natural: Size) -> Result<PreparedPixels, String> {
    // The first tile is the largest, so the scratch canvas holds any.
    let first = plan_read_tiles(natural).into_iter().next().ok_or(UNREAD)?;
    let scratch =
        Canvas::new_readable(first.width, first.height).map_err(|error| error.to_string())?;
    read_image_pixels(natural, |tile| {
        scratch
            .read_image_tile(image, tile.x, tile.y, tile.width, tile.height)
            .map(Pixels::into_rgba)
    })
    .map_err(|error| error.to_string())
}

fn to_platform(rect: Rect) -> platform::image::Rect {
    platform::image::Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}
