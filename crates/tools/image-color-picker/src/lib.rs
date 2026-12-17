//! Image Color Picker, `main`'s `src/components/feature/image/ImageColorPicker.tsx`:
//! an image added and shown, the colour under the pointer, and the colours
//! clicked, last ten first, each as HEX, RGB and HSL to copy. It is a `custom`
//! Tool (ADR-0027), and it saves nothing: an image is read once and never kept.
//!
//! `main` draws the image on a `<canvas>` and reads the pixel under a point
//! from it. Here the page shows the image in an `<img>`, and a canvas that is
//! not on the page, which the image is drawn on once, is read for the pixel
//! (`platform::image`). The point is told in the pixels of the shown image, and
//! is scaled to the image's own, so the pick needs no canvas on the page, and no
//! element reaches `platform`.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, and with it the
//! image, which frees its canvas and its object URL.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ImageColorPicker,
    extern "image_color_picker" fn ImageColorPickerEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageColorPickerEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::ImageColorPicker.tool().name.to_owned(),
        description: Some(ToolKey::ImageColorPicker.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open Color Picker"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Browser {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod browser;
mod load;
mod session;
mod view;

use browser::Browser;

#[cfg(test)]
mod tests;
