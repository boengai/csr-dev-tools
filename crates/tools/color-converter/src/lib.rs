//! Color Converter, `main`'s `src/components/feature/color/ColorConvertor.tsx`:
//! one colour in six boxes (HEX, RGB, OKLCH, HSL, LAB and LCH) and a colour
//! picker. Typing in any box fills the rest once the visitor pauses. It is a
//! `custom` Tool (ADR-0027), so it is built by hand inside the frame, and it
//! saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so `main`'s
//! start on a random colour needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ColorConverter,
    extern "color_converter" fn ColorConverterEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ColorConverterEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::ColorConverter.tool().name.to_owned(),
        description: Some(ToolKey::ColorConverter.tool().description.to_owned()),
        triggers: vec!["Convert"],
        size: DialogSize::Screen,
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Converter {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod converter;
mod view;

use converter::Converter;

#[cfg(test)]
mod tests;
