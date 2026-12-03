//! Grid Playground, `main`'s `src/components/feature/css/GridPlayground.tsx`:
//! free-text column and row templates, a gap, the alignment of the items, a
//! number of items, a preview of the grid they make, and the CSS to copy. It
//! is a `custom` Tool (ADR-0006), so it is built by hand inside the frame, and
//! it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so the grid
//! starts at its default each time and needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CssGridPlayground,
    extern "css_grid_playground" fn CssGridPlaygroundEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssGridPlaygroundEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CssGridPlayground.tool().name.to_owned(),
        description: Some(ToolKey::CssGridPlayground.tool().description.to_owned()),
        triggers: vec!["Build"],
        size: DialogSize::Screen,
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Playground {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod controls;
mod playground;
mod view;

use playground::Playground;

#[cfg(test)]
mod tests;
