//! Border Radius Generator, `main`'s `src/components/feature/css/BorderRadiusGenerator.tsx`:
//! a slider for the radius of each corner of a box, a switch to give each
//! corner a vertical radius of its own (an elliptical corner), a preview of the
//! box over a background of the visitor's choosing, and the CSS to copy. It is
//! a `custom` Tool (ADR-0006), so it is built by hand inside the frame, and it
//! saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so the radii
//! start at their default each time and need no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CssBorderRadiusGenerator,
    extern "css_border_radius_generator" fn CssBorderRadiusGeneratorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssBorderRadiusGeneratorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CssBorderRadiusGenerator.tool().name.to_owned(),
        description: Some(
            ToolKey::CssBorderRadiusGenerator
                .tool()
                .description
                .to_owned(),
        ),
        triggers: vec!["Build"],
        size: DialogSize::Screen,
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Generator {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod generator;
mod view;

use generator::Generator;

#[cfg(test)]
mod tests;
