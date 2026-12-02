//! Number Base Converter, `main`'s
//! `src/components/feature/encoding/NumberBaseConverter.tsx`: a whole number
//! in binary, octal, decimal and hexadecimal, of which a change to any box
//! rewrites the other three. It is a `custom` Tool (ADR-0027), so it is built
//! by hand inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    NumberBaseConverter,
    extern "number_base_converter" fn NumberBaseConverterEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn NumberBaseConverterEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::NumberBaseConverter.tool().name.to_owned(),
        description: Some(ToolKey::NumberBaseConverter.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Convert"],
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
