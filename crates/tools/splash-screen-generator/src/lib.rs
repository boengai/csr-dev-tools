//! Splash Screen Generator, `main`'s
//! `src/components/feature/image/SplashScreenGenerator.tsx`: an image added, a
//! background colour and a scale chosen, and Generate All Assets draws it to
//! the splash screens of 25 iOS devices in both orientations and to ten
//! Android and PWA icons (eight standard, two maskable), with the HTML meta
//! tags and the manifest `icons` that name them and a ZIP of the files. It
//! saves nothing: files are never saved.
//!
//! `main` draws each asset by `createScaledDrawer` (Pillow-faithful Lanczos
//! reductions at a reducing gap of 2) over the background, and asks the canvas
//! for a PNG. Here [`scaled`] is that drawer over `logic-resample` and
//! `platform::image`, and the PNG is the browser's own, so the bytes are the
//! ones `main` gives in the same browser.
//!
//! An image that is not an image to the browser is a toast when it is added;
//! one that decodes but has no size of its own (an SVG with only a `viewBox`)
//! gets sixty screens of the background alone, as on `main`.

mod controls;
mod make;
mod pane;
mod scaled;

use logic_splash_screen::{INITIAL_BACKGROUND, INITIAL_SCALE};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::AssetsProps;

use self::controls::draw_controls;
use self::make::{make, zip};
use self::pane::draw_source;

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    SplashScreenGenerator,
    extern "splash_screen_generator" fn SplashScreenGeneratorEntry() -> ToolView<FileProcessor>
);

/// The controls bag, `main`'s `SplashControls`: the background as `#rrggbb`,
/// and the scale as the text of the range (so it may be empty, or a lone minus,
/// until the number box loses focus).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Controls {
    pub(crate) background: String,
    pub(crate) image_scale: String,
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn SplashScreenGeneratorEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_assets(AssetsProps {
        title: ToolKey::SplashScreenGenerator.tool().name.to_owned(),
        description: Some(ToolKey::SplashScreenGenerator.tool().description.to_owned()),
        trigger_label: "Generate Splash Screens",
        upload_label: "Select image to generate splash screens",
        noun: "image",
        // The picker offers these four; a drop of any other image is still read (ADR-0016).
        accept: "image/png,image/jpeg,image/webp,image/svg+xml",
        validate: Some("image/*"),
        reject_label: "Please select an image file",
        error_label: Some("Could not generate assets from this image"),
        pending_label: "Generating",
        placeholder: "Set the background and scale, then press Generate All Assets",
        // Sixty images are slow on purpose: they are made when the button is pressed.
        action_label: Some("Generate All Assets"),
        zip_prefix: "splash-screen-assets",
        initial: Controls {
            background: INITIAL_BACKGROUND.to_owned(),
            image_scale: INITIAL_SCALE.to_owned(),
        },
        controls: Some(draw_controls),
        source: draw_source,
        process: make,
        zip,
    })
}

#[cfg(test)]
mod tests;
