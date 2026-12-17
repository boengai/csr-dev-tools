//! The PNG, drawn on a canvas when its Download is pressed, `main`'s
//! `generatePlaceholderCanvas` and `canvasToBlob`. The canvas is the browser's
//! (ADR-0033), and the maths of the font is `logic-placeholder-image`'s.

use logic_placeholder_image::{Placeholder, canvas_font_size, css_font};
use platform::image::{Canvas, Encoded, Format, Rect, TextAlign, TextBaseline};
use ui::shells::generator::PictureFile;

/// The image as a PNG: the background, then the text in the middle, in the
/// largest bold font that fits it. What the browser cannot do (no 2D context, a
/// canvas too large to encode) is the reason it could not be made.
pub(crate) async fn draw(image: &Placeholder) -> Result<PictureFile, String> {
    let canvas = paint(image).map_err(|error| error.to_string())?;
    let Encoded { mime_type, bytes } = canvas
        .encode(Format::Png, None)
        .await
        .map_err(|error| error.to_string())?;
    Ok(PictureFile { mime_type, bytes })
}

fn paint(image: &Placeholder) -> Result<Canvas, platform::Error> {
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    let canvas = Canvas::new(image.width, image.height)?;
    canvas.set_fill_color(&image.bg_color)?;
    canvas.fill_rect(Rect {
        x: 0.0,
        y: 0.0,
        width,
        height,
    })?;
    let text = image.display_text();
    let size = canvas_font_size(image.width, image.height, |size| {
        canvas.set_font(&css_font(size))?;
        canvas.measure_text(&text)
    })?;
    canvas.set_font(&css_font(size))?;
    canvas.set_fill_color(&image.text_color)?;
    canvas.set_text_align(TextAlign::Center)?;
    canvas.set_text_baseline(TextBaseline::Middle)?;
    canvas.fill_text(&text, width / 2.0, height / 2.0)?;
    Ok(canvas)
}
