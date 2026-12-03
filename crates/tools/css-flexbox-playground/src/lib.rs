//! Flexbox Playground, `main`'s `src/components/feature/css/FlexboxPlayground.tsx`:
//! four selects for the container, a gap, buttons that add and remove items, a
//! panel for the item that was clicked, a preview of the flex container they
//! make, and the CSS to copy. It is a `custom` Tool (ADR-0006), so it is built by
//! hand inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so the container
//! starts at its default each time and needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CssFlexboxPlayground,
    extern "css_flexbox_playground" fn CssFlexboxPlaygroundEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssFlexboxPlaygroundEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CssFlexboxPlayground.tool().name.to_owned(),
        description: Some(ToolKey::CssFlexboxPlayground.tool().description.to_owned()),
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
mod state;
mod view;

use state::Playground;

#[cfg(test)]
mod tests;
