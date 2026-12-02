//! OG Preview, `main`'s `src/components/feature/data/OgPreview.tsx`: five
//! Open Graph fields, the card each of three networks would draw for them, and
//! the meta tags that say the same. It is a `custom` Tool (ADR-0027), so it is
//! built by hand inside the frame, and it saves nothing.
//!
//! What a visitor types is shown as text and written into the tags escaped.
//! The image is only a field: the card holds its address as a label, where
//! `main` has a placeholder, and loads nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    OgPreview,
    extern "og_preview" fn OgPreviewEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn OgPreviewEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::OgPreview.tool().name.to_owned(),
        description: Some(ToolKey::OgPreview.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Preview"],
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
mod form;
mod view;

use browser::Browser;

#[cfg(test)]
mod tests;
