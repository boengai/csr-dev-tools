//! Image Converter, `main`'s `src/components/feature/image/ImageConvertor.tsx`:
//! many images added, each re-encoded by the browser as the format chosen, at
//! the quality chosen for a lossy one, with a download for each and a ZIP of
//! them all. It saves nothing: files are never saved.
//!
//! `main` draws each image on a canvas of its own size and asks for its data
//! URL. Here the same canvas is asked for its file by `toBlob`
//! (`platform::image`): the browser's encoder is the same, so the file is the
//! same one. A JPEG is drawn over white first, since it has no transparency. A
//! file already in a lossless target format is handed back as it is, as on
//! `main`.
//!
//! `main` bounds nothing; here an image of more than 2^26 pixels (`main`'s own
//! buffering limit) is refused before a canvas is made, so a file with a huge
//! size in its header cannot ask the browser for a canvas of that size.

mod controls;
mod convert;

use logic_image_convert::{INITIAL_FORMAT, INITIAL_QUALITY, format_of, output_name};
use logic_zip::{ZipTime, zip_store};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{ActionIcon, BatchProps, Noun, Source};

use self::controls::draw_controls;
use self::convert::convert;

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    ImageConverter,
    extern "image_converter" fn ImageConverterEntry() -> ToolView<FileProcessor>
);

/// The controls bag, `main`'s `ImageConvertorSettings`: the type the files are
/// written as, and the quality, as the value of its option.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Controls {
    pub(crate) format: String,
    pub(crate) quality: String,
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageConverterEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_batch(BatchProps {
        title: ToolKey::ImageConverter.tool().name.to_owned(),
        description: Some(ToolKey::ImageConverter.tool().description.to_owned()),
        trigger_label: "Convert Images",
        upload_label: "Select images from your device",
        noun: Noun {
            one: "image",
            other: "images",
        },
        accept: "image/*",
        reject_label: "Skipped files that are not images",
        failure_label: "Image conversion failed — try a different format or smaller file",
        action_label: "Convert",
        action_icon: ActionIcon::Image,
        result_label: "Converted",
        zip_prefix: "converted",
        initial: Controls {
            format: INITIAL_FORMAT.to_owned(),
            quality: INITIAL_QUALITY.to_owned(),
        },
        controls: draw_controls,
        ready: |_| true,
        process: convert,
        output_name: result_name,
        zip: zip_converted,
    })
}

/// `csr-dev-tools_<name>_<time>.<extension>`, `main`'s
/// `parseFileName(file.name, settings.format)`.
fn result_name(source: &Source, controls: &Controls) -> String {
    let extension = format_of(&controls.format).map_or("png", |format| format.extension);
    let now = platform::date::now().unwrap_or_default();
    output_name(source.name(), extension, now)
}

/// The ZIP of the results, stored as `main`'s `buildZipBlob` stores it.
fn zip_converted(entries: &[(&str, &[u8])], now: i64) -> Result<Vec<u8>, String> {
    zip_store(entries, ZipTime::from_unix_millis(now)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
