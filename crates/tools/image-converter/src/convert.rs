//! The conversion: `main`'s `convertImageFormat` and `processImage` for one
//! image at a format and a quality, with the size of image it will draw
//! bounded first.

use std::rc::Rc;

use logic_image_compress::within_limit;
use logic_image_convert::{format_of, needs_encoding, quality_number};
use platform::image::{Canvas, Format, Image, Rect};
use ui::shells::file_processor::{BatchOutput, Source};
use ui::shells::generator::Making;

use crate::Controls;

/// Why there is no file, `main`'s messages for an image the browser could not
/// load or that has no size, and for a format it does not offer.
const LOAD_FAILED: &str = "Image loading failed: Failed to load image";
const NO_SIZE: &str = "Invalid image dimensions: image appears to be corrupted or empty";
const TOO_LARGE: &str = "Image is too large to convert";
const CANVAS_FAILED: &str = "Failed to convert canvas to blob";

pub(crate) fn convert(source: Rc<Source>, controls: Controls) -> Making<BatchOutput> {
    Box::pin(async move { encode(&source, &controls).await })
}

/// The type `toBlob` is asked for, for a type the control offers.
pub(crate) fn encoder_for(mime_type: &str) -> Option<Format> {
    Some(match mime_type {
        "image/png" => Format::Png,
        "image/jpeg" => Format::Jpeg,
        "image/webp" => Format::Webp,
        "image/avif" => Format::Avif,
        "image/gif" => Format::Gif,
        "image/bmp" => Format::Bmp,
        _ => return None,
    })
}

/// The file `source` becomes under the controls. Its size is its own, as on
/// `main`: converting never changes the pixels.
async fn encode(source: &Source, controls: &Controls) -> Result<BatchOutput, String> {
    let (format, encoder) = format_of(&controls.format)
        .and_then(|format| encoder_for(format.mime_type).map(|kind| (format, kind)))
        .ok_or_else(|| format!("Invalid target format: {}", controls.format))?;
    let image = source.image().ok_or(LOAD_FAILED)?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 {
        return Err(NO_SIZE.to_owned());
    }
    if !needs_encoding(source.mime_type(), format.mime_type) {
        return Ok(as_it_is(source, (width, height)));
    }
    if !within_limit(width, height) {
        return Err(TOO_LARGE.to_owned());
    }
    let canvas = painted(image, (width, height), encoder == Format::Jpeg)
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    let quality = quality_number(&controls.quality);
    let encoded = canvas
        .encode(encoder, Some(quality))
        .await
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    if encoded.bytes.is_empty() {
        return Err(CANVAS_FAILED.to_owned());
    }
    Ok(BatchOutput {
        mime_type: encoded.mime_type,
        bytes: encoded.bytes,
        width,
        height,
    })
}

/// A canvas of the image's own size with the image drawn on it, over white
/// for a JPEG, which has no transparency: `main` fills it with white first.
fn painted(
    image: &Image,
    (width, height): (u32, u32),
    over_white: bool,
) -> Result<Canvas, platform::Error> {
    let area = Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(width),
        height: f64::from(height),
    };
    let canvas = Canvas::new(width, height)?;
    if over_white {
        canvas.set_fill_color("#ffffff")?;
        canvas.fill_rect(area)?;
    }
    canvas.draw_image(image, area)?;
    Ok(canvas)
}

/// The file itself, for a type that needs no quality and is the target's
/// already: `main` reads it back as a data URL, unchanged.
pub(crate) fn as_it_is(source: &Source, (width, height): (u32, u32)) -> BatchOutput {
    BatchOutput {
        mime_type: source.mime_type().to_owned(),
        bytes: source.bytes().to_vec(),
        width,
        height,
    }
}
