//! Image Cropper, `main`'s `src/components/feature/image/ImageCropper.tsx`: an
//! image added, a crop marked on it with the crop box, and the part inside it
//! cut out, to download. It saves nothing: files are never saved.
//!
//! `main` wraps `react-image-crop` around the `<img>`; here the crop box is
//! `ui`'s `CropBox` (ADR-0033), which holds the crop in pixels of the image as
//! it is shown. The cut is the browser's own `drawImage` of the crop, in the
//! file's pixels, onto a canvas the size of the crop, encoded as the source's
//! own type, as on `main`.
//!
//! `main` asks no bound of the crop and has no words for an image the browser
//! cannot load. Here a crop of more than `logic_image_crop::MAX_PIXELS` is
//! refused before a canvas is made, and an image that did not load says so in
//! the status slot, with `main`'s words for the same failure in Image
//! Compressor.

mod cut;
mod pane;
mod panes;

use logic_image_crop::{CropState, download_name};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{FileOutput, FileProps, Source};

use self::cut::cut;
use self::panes::{draw_controls, draw_result, draw_source};

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    ImageCropper,
    extern "image_cropper" fn ImageCropperEntry() -> ToolView<FileProcessor>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageCropperEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_file(FileProps {
        title: ToolKey::ImageCropper.tool().name.to_owned(),
        description: Some(ToolKey::ImageCropper.tool().description.to_owned()),
        trigger_label: "Crop Image",
        upload_label: "Select image to crop",
        noun: "image",
        accept: "image/*",
        reject_label: "Please select an image file",
        error_label: None,
        initial: CropState::default(),
        // The crop is committed when the pointer is released: nothing to wait for.
        debounce: None,
        controls: draw_controls,
        source: draw_source,
        process: cut,
        result: draw_result,
        download_name: name,
    })
}

/// `cropped-` and the source's name, with the source's own extension.
fn name(_: &FileOutput, source: &Source, _: &CropState) -> String {
    download_name(source.name())
}

#[cfg(test)]
mod tests;
