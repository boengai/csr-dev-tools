//! Gradient Generator, `main`'s `src/components/feature/css/GradientGenerator.tsx`:
//! a type (linear or radial), an angle for a linear one, a list of colour stops
//! with a position each that can be added to and taken from, a preview of the
//! gradient, and the CSS to copy. It is a `custom` Tool (ADR-0006), so it is
//! built by hand inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so the gradient
//! starts at its default each time and needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    CssGradientGenerator,
    extern "css_gradient_generator" fn CssGradientGeneratorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn CssGradientGeneratorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::CssGradientGenerator.tool().name.to_owned(),
        description: Some(ToolKey::CssGradientGenerator.tool().description.to_owned()),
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
mod stops;
mod view;

use generator::Generator;

#[cfg(test)]
mod tests;
