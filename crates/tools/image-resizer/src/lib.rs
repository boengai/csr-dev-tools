//! Image Resizer, `main`'s `src/components/feature/image/ImageResizer.tsx`: many
//! images brought to a size, each written as the format chosen (or its own) at
//! the quality chosen for a lossy one, with a download for each and a ZIP of
//! them all. It saves nothing: files are never saved.
//!
//! Three modes (`main`'s `ImageResizeMode`): *Fit within* shrinks an image to
//! the box and never enlarges it, *Exact — crop to fill* scales it to cover the
//! box and crops the overflow from the centre, and *Exact — stretch* scales
//! each axis alone. A reduction is resampled on the CPU with Lanczos
//! (`logic-resample`, Pillow's reducing gap of 3, ADR-0025) as `main` does; the
//! rest is drawn by the browser, and the file is written by its `toBlob`
//! (`platform::image`), over white for a JPEG.
//!
//! `main` bounds nothing; here a canvas of more than 2^26 pixels (`main`'s own
//! buffering limit) is refused before it is made, so a box of a million pixels
//! each way cannot ask the browser for a canvas of that size.

mod controls;
mod convert;
mod scaled;
mod writable;

use dioxus::prelude::use_future;
use logic_image_convert::{format_of, output_name};
use logic_image_resize::{INITIAL_MODE, INITIAL_QUALITY, Mode, ORIGINAL, is_ready, resolve_format};
use logic_zip::{ZipTime, zip_store};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{ActionIcon, BatchProps, Noun, Source};

use self::controls::draw_controls;
use self::convert::resize;

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    ImageResizer,
    extern "image_resizer" fn ImageResizerEntry() -> ToolView<FileProcessor>
);

/// The controls bag, `main`'s `ImageResizerSettings`: the two sides (none while
/// a box is blank), the mode, the format as the value of its option, and the
/// quality as the value of its option.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Controls {
    pub(crate) width: Option<f64>,
    pub(crate) height: Option<f64>,
    pub(crate) mode: Mode,
    pub(crate) format: String,
    pub(crate) quality: String,
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageResizerEntry((): ()) -> ToolView<FileProcessor> {
    // The Format control lists what the browser writes, which takes it a moment
    // to say: ask as the Tool opens, not when the first image is added.
    use_future(|| async { drop(writable::writable().await) });
    ToolView::file_processor_batch(BatchProps {
        title: ToolKey::ImageResizer.tool().name.to_owned(),
        description: Some(ToolKey::ImageResizer.tool().description.to_owned()),
        trigger_label: "Resize Images",
        upload_label: "Select images from your device",
        noun: Noun {
            one: "image",
            other: "images",
        },
        accept: "image/*",
        reject_label: "Skipped files that are not images",
        failure_label: "Image resizing failed — try a different format or smaller file",
        action_label: "Resize",
        action_icon: ActionIcon::Image,
        result_label: "Resized",
        zip_prefix: "resized",
        initial: Controls {
            width: None,
            height: None,
            mode: INITIAL_MODE,
            format: ORIGINAL.to_owned(),
            quality: INITIAL_QUALITY.to_owned(),
        },
        controls: draw_controls,
        ready: |controls| is_ready(controls.mode, controls.width, controls.height),
        process: resize,
        output_name: result_name,
        zip: zip_resized,
    })
}

/// `csr-dev-tools_<name>_<time>.<extension>`, `main`'s
/// `parseFileName(file.name, resolveFormat(format, file))`.
fn result_name(source: &Source, controls: &Controls) -> String {
    let written = resolve_format(&controls.format, source.mime_type(), &writable::known());
    let extension = format_of(&written).map_or("png", |format| format.extension);
    let now = platform::date::now().unwrap_or_default();
    output_name(source.name(), extension, now)
}

/// The ZIP of the results, stored as `main`'s `buildZipBlob` stores it.
fn zip_resized(entries: &[(&str, &[u8])], now: i64) -> Result<Vec<u8>, String> {
    zip_store(entries, ZipTime::from_unix_millis(now)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
