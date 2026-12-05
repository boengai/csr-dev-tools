//! The cut: `main`'s `cropImageCanvas`, with the size of canvas bounded first.

use std::rc::Rc;

use logic_image_crop::{CropState, clamp_region, output_format};
use platform::image::{Canvas, Format, Rect};
use ui::shells::file_processor::{FileOutput, Source};
use ui::shells::generator::Making;

/// Why there is no file. The first two are Image Compressor's words for the same
/// failures, since `main`'s cropper has none (it shows a broken image and an
/// empty result); the others are `main`'s.
const LOAD_FAILED: &str = "Image loading failed: Failed to load image";
const NO_SIZE: &str = "Invalid image dimensions: image appears to be corrupted or empty";
const TOO_LARGE: &str = "Image is too large to crop";
const CANVAS_FAILED: &str = "Failed to convert canvas to blob";

pub(crate) fn cut(source: Rc<Source>, state: CropState) -> Making<FileOutput> {
    Box::pin(async move { encode(&source, &state).await })
}

/// The type `main` encodes as: the file's own, so `toBlob` writes what the
/// browser can, and PNG for the rest.
pub(crate) fn format(mime_type: &str) -> Format {
    match output_format(mime_type) {
        "image/jpeg" => Format::Jpeg,
        "image/webp" => Format::Webp,
        _ => Format::Png,
    }
}

async fn encode(source: &Source, state: &CropState) -> Result<FileOutput, String> {
    let image = source.image().ok_or(LOAD_FAILED)?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 {
        return Err(NO_SIZE.to_owned());
    }
    let region = clamp_region(state.region_for((width, height)), width, height);
    if !region.within_limit() {
        return Err(TOO_LARGE.to_owned());
    }
    let (Ok(out_w), Ok(out_h)) = (u32::try_from(region.width), u32::try_from(region.height)) else {
        return Err(TOO_LARGE.to_owned());
    };
    let canvas = Canvas::new(out_w, out_h).map_err(|_| CANVAS_FAILED.to_owned())?;
    let from = Rect {
        x: to_f64(region.x),
        y: to_f64(region.y),
        width: to_f64(region.width),
        height: to_f64(region.height),
    };
    let to = Rect {
        x: 0.0,
        y: 0.0,
        width: from.width,
        height: from.height,
    };
    canvas
        .draw_image_region(image, from, to)
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    let encoded = canvas
        .encode(format(source.mime_type()), None)
        .await
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    if encoded.bytes.is_empty() {
        return Err(CANVAS_FAILED.to_owned());
    }
    Ok(FileOutput {
        mime_type: encoded.mime_type,
        bytes: encoded.bytes,
    })
}

/// A pixel count as the number a canvas takes. It is held below 2^26 pixels.
#[expect(
    clippy::cast_precision_loss,
    reason = "a pixel count below 2^26 per side is exact in an f64"
)]
fn to_f64(pixels: i64) -> f64 {
    pixels as f64
}
