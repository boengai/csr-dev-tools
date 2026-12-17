//! Favicon Generator, `main`'s `src/components/feature/image/FaviconGenerator.tsx`:
//! an image added, drawn to six favicon sizes (16, 32, 48, 180, 192 and 512 px),
//! with the HTML link tags that name them and a ZIP of the files. It saves
//! nothing: files are never saved.
//!
//! `main` draws each size by `createScaledDrawer` (Pillow-faithful Lanczos
//! reductions at a reducing gap of 2) and asks the canvas for a PNG. Here
//! [`scaled`] is that drawer over `logic-resample` and `platform::image`, and
//! the PNG is the browser's own, so the bytes are the ones `main` gives in the
//! same browser. `main` has no `.ico` and no manifest, so neither has this.
//!
//! An image that is not an image to the browser is a toast when it is added; one
//! that decodes but has no size of its own (an SVG with only a `viewBox`) gets
//! six blank favicons, as on `main`.

mod make;
mod pane;
mod scaled;

use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::AssetsProps;

use self::make::{make, zip};
use self::pane::draw_source;

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    FaviconGenerator,
    extern "favicon_generator" fn FaviconGeneratorEntry() -> ToolView<FileProcessor>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn FaviconGeneratorEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_assets(AssetsProps {
        title: ToolKey::FaviconGenerator.tool().name.to_owned(),
        description: Some(ToolKey::FaviconGenerator.tool().description.to_owned()),
        trigger_label: "Generate Favicons",
        upload_label: "Select image to generate favicons",
        noun: "image",
        // The picker offers these four; a drop of any other image is still read (ADR-0016).
        accept: "image/png,image/jpeg,image/webp,image/svg+xml",
        validate: Some("image/*"),
        reject_label: "Please select an image file",
        error_label: Some("Could not generate favicons from this image"),
        pending_label: "Generating favicons…",
        placeholder: "Add an image to generate its favicons",
        // The favicons are made as the image is added: no Process button.
        action_label: None,
        zip_prefix: "favicons",
        initial: (),
        controls: None,
        source: draw_source,
        process: make,
        zip,
    })
}

#[cfg(test)]
mod tests;
