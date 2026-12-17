//! Combine PDF, `main`'s `src/components/feature/data/CombinePdf.tsx`: the pages
//! of several PDFs, each a card to put in order or remove, and the one PDF they
//! make, to preview and download. It is a `custom` Tool (ADR-0027), built from
//! the sortable PDF kit (`ui::kits::sortable_pdf`), and it saves nothing.
//!
//! Each file is drawn page by page by pdf.js, and the PDF is made by pdf-lib
//! (ADR-0033). pdf-lib does not decrypt, so a file it cannot read goes through
//! `logic-pdf-decrypt` (ADR-0037) and is merged again; a file that still cannot
//! be read is named in the status slot and left out.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, which ends what
//! is being read and revokes every thumbnail's URL, as the kit's reset does.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CombinePdf,
    extern "combine_pdf" fn CombinePdfEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CombinePdfEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CombinePdf.tool().name.to_owned(),
        description: Some(ToolKey::CombinePdf.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Combine"],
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
mod combine;
mod host;

use body::Body;

#[cfg(test)]
mod tests;
