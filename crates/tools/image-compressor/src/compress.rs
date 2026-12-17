//! The compression: `main`'s `process` and `processImage` for a JPEG or WebP at
//! a quality, with the size of image it will draw bounded first.

use std::rc::Rc;

use logic_image_compress::{encoder_quality, within_limit};
use platform::image::{Canvas, Format, Rect};
use ui::shells::file_processor::{FileOutput, Source};
use ui::shells::generator::Making;

use crate::Controls;

/// Why there is no file, `main`'s messages for an image the browser could not
/// load or that has no size.
const LOAD_FAILED: &str = "Image loading failed: Failed to load image";
const NO_SIZE: &str = "Invalid image dimensions: image appears to be corrupted or empty";
const TOO_LARGE: &str = "Image is too large to compress";
const CANVAS_FAILED: &str = "Failed to convert canvas to blob";

#[expect(
    clippy::needless_pass_by_value,
    reason = "the shell's `ProcessFile` hands the controls over by value, since a run outlives the call"
)]
pub(crate) fn compress(source: Rc<Source>, controls: Controls) -> Making<FileOutput> {
    let quality = controls.quality;
    Box::pin(async move { encode(&source, quality).await })
}

/// The file `source` is re-encoded to: its own type, so WebP stays WebP and
/// anything else is JPEG (`main`'s `getSafeImageFormat`).
async fn encode(source: &Source, quality: f64) -> Result<FileOutput, String> {
    let image = source.image().ok_or(LOAD_FAILED)?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 {
        return Err(NO_SIZE.to_owned());
    }
    if !within_limit(width, height) {
        return Err(TOO_LARGE.to_owned());
    }
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(width),
        height: f64::from(height),
    };
    let canvas = Canvas::new(width, height).map_err(|_| CANVAS_FAILED.to_owned())?;
    let format = if source.mime_type() == "image/webp" {
        Format::Webp
    } else {
        // A JPEG has no transparency: `main` fills it with white first.
        canvas
            .set_fill_color("#ffffff")
            .and_then(|()| canvas.fill_rect(whole))
            .map_err(|_| CANVAS_FAILED.to_owned())?;
        Format::Jpeg
    };
    canvas
        .draw_image(image, whole)
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    let encoded = canvas
        .encode(format, Some(encoder_quality(quality)))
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
