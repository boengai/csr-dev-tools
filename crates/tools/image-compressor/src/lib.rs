//! Image Compressor, `main`'s `src/components/feature/image/ImageCompressor.tsx`:
//! a JPEG or WebP added, re-encoded by the browser at a quality, and shown beside
//! the original with what it saved, to download. It saves nothing: files are
//! never saved.
//!
//! `main` draws the image on a canvas of its own size and asks for its data URL
//! at `quality / 100`. Here the same canvas is asked for its file by `toBlob`
//! (`platform::image`): the browser's encoder is the same, so the file is the
//! same one. A JPEG is drawn over white first, since it has no transparency.
//!
//! `main` bounds nothing; here an image of more than 2^26 pixels (`main`'s own
//! buffering limit) is refused before a canvas is made, so a file with a huge
//! size in its header cannot ask the browser for a canvas of that size.

mod compress;
mod panes;

use std::time::Duration;

use logic_image_compress::{INITIAL_QUALITY, download_name};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{FileOutput, FileProps, Source};

use self::compress::compress;
use self::panes::{draw_controls, draw_result, draw_source};

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    ImageCompressor,
    extern "image_compressor" fn ImageCompressorEntry() -> ToolView<FileProcessor>
);

/// The controls bag, `main`'s `CompressControls`: the quality, as the number
/// `main` makes of the control's text (so it may be out of range, or not a
/// number, until the box loses focus).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Controls {
    pub(crate) quality: f64,
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageCompressorEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_file(FileProps {
        title: ToolKey::ImageCompressor.tool().name.to_owned(),
        description: Some(ToolKey::ImageCompressor.tool().description.to_owned()),
        trigger_label: "Compress Image",
        upload_label: "Select JPEG or WebP image",
        noun: "image",
        accept: "image/jpeg,image/webp",
        reject_label: "Image compression supports JPEG and WebP formats",
        error_label: Some("Compression failed — try a different image"),
        initial: Controls {
            quality: INITIAL_QUALITY,
        },
        // The quality slider is dragged like typing: compress once it rests.
        debounce: Some(Duration::from_millis(300)),
        controls: draw_controls,
        source: draw_source,
        process: compress,
        result: draw_result,
        download_name: name,
    })
}

/// The output keeps the source's format: WebP stays WebP, JPEG stays JPEG.
fn name(file: &FileOutput, source: &Source, _: &Controls) -> String {
    download_name(source.name(), &file.mime_type)
}

#[cfg(test)]
mod tests;
