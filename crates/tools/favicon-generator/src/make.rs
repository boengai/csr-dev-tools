//! The favicons: `main`'s `generateFavicons` and the `process` of
//! `FaviconGenerator.tsx`.

use std::rc::Rc;

use logic_favicon::{FAVICON_SIZES, Letterbox, PNG, link_tags};
use logic_zip::{ZipTime, zip_store};
use platform::image::{Canvas, Format};
use ui::shells::file_processor::{
    Asset, AssetGroup, AssetText, AssetsOutput, Progress, Source, TextBlock,
};
use ui::shells::generator::Making;

use crate::scaled::ScaledDrawer;

/// Why there are no favicons, `main`'s words where it has them.
const NO_CONTEXT: &str = "Canvas 2D context unavailable";
const NO_IMAGE: &str = "Image loading failed: Failed to load image";
const NOT_PNG: &str = "Failed to convert canvas to blob";

pub(crate) fn make(source: Rc<Source>, (): (), _: Progress) -> Making<AssetsOutput> {
    Box::pin(async move { generate(&source).await })
}

/// The six favicons, in `main`'s order, and the tags that name them. The tags
/// are the same for every image and are not part of the ZIP.
pub(crate) async fn generate(source: &Source) -> Result<AssetsOutput, String> {
    let image = source.image().ok_or(NO_IMAGE)?;
    let natural = (image.width(), image.height());
    // One drawer for every size, so the source's pixels are read once.
    let mut drawer = ScaledDrawer::new(image, logic_favicon::REDUCING_GAP);
    let mut assets = Vec::with_capacity(FAVICON_SIZES.len());
    for size in FAVICON_SIZES {
        let canvas = Canvas::new(size.width, size.height).map_err(|_| NO_CONTEXT.to_owned())?;
        if let Some(at) = logic_favicon::letterbox(natural, size) {
            drawer.draw_whole(&canvas, rect(at))?;
        }
        let png = canvas
            .encode(Format::Png, None)
            .await
            .map_err(|_| NOT_PNG.to_owned())?;
        if png.bytes.is_empty() {
            return Err(NOT_PNG.to_owned());
        }
        let mime_type = if png.mime_type.is_empty() {
            PNG.to_owned()
        } else {
            png.mime_type
        };
        assets.push(Asset::new(
            size.name.to_owned(),
            mime_type,
            png.bytes,
            size.caption(),
        ));
    }
    Ok(AssetsOutput {
        groups: vec![AssetGroup {
            label: "Favicons",
            assets,
        }],
        texts: vec![AssetText::new(TextBlock::new(
            "HTML link tags",
            link_tags(),
        ))],
    })
}

fn rect(at: Letterbox) -> logic_resample::Rect {
    logic_resample::Rect {
        x: at.x,
        y: at.y,
        width: at.width,
        height: at.height,
    }
}

/// The shell's ZIP: `logic-zip`'s store-mode archive, stamped with the time.
pub(crate) fn zip(entries: &[(&str, &[u8])], now_millis: i64) -> Result<Vec<u8>, String> {
    zip_store(entries, ZipTime::from_unix_millis(now_millis)).map_err(|error| error.to_string())
}
