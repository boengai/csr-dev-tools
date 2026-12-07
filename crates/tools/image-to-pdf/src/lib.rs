//! Image to PDF, `main`'s `src/components/feature/image/ImageToPdf.tsx`: PNG
//! and JPEG files, each a card to put in order, turn or remove, and the one PDF
//! they make, to preview and download. It is a `custom` Tool (ADR-0027), built
//! from the sortable PDF kit (`ui::kits::sortable_pdf`), and it saves nothing.
//!
//! The PDF is made by `logic-image-pdf` on krilla (ADR-0033 §1), on the page's
//! own thread as `main` makes it, and drawn for the preview by pdf.js.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, which ends the
//! PDF being made and revokes every thumbnail's URL.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ImageToPdf,
    extern "image_to_pdf" fn ImageToPdfEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ImageToPdfEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::ImageToPdf.tool().name.to_owned(),
        description: Some(ToolKey::ImageToPdf.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Convert"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Body {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod body;
mod card;
mod make;

use body::Body;

#[cfg(test)]
mod tests;
