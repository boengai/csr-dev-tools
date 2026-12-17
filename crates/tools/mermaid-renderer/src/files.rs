//! The two files of a diagram: the sanitised SVG itself, and a PNG of it drawn
//! at twice its size.

use std::future::ready;

use bridges::SanitizedMarkup;
use logic_mermaid_renderer::png_size;
use platform::image::{Canvas, Format, Rect, decode};
use ui::shells::transformer::FileBytes;

#[expect(
    clippy::needless_pass_by_value,
    reason = "`DiagramFile::bytes` takes the markup itself"
)]
pub(crate) fn svg(markup: SanitizedMarkup) -> FileBytes {
    Box::pin(ready(Ok(markup.as_str().as_bytes().to_vec())))
}

pub(crate) fn png(markup: SanitizedMarkup) -> FileBytes {
    Box::pin(async move { rasterised(markup.as_str()).await })
}

async fn rasterised(svg: &str) -> Result<Vec<u8>, String> {
    let size = png_size(svg).ok_or_else(|| "Invalid SVG".to_owned())?;
    let said = |error: platform::Error| error.to_string();
    let image = decode(svg.as_bytes(), "image/svg+xml;charset=utf-8")
        .await
        .map_err(said)?;
    let canvas = Canvas::new(size.width, size.height).map_err(said)?;
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(size.width),
        height: f64::from(size.height),
    };
    canvas.draw_image(&image, whole).map_err(said)?;
    let encoded = canvas.encode(Format::Png, None).await.map_err(said)?;
    Ok(encoded.bytes)
}
