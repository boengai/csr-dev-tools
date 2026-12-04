//! Protobuf to JSON, `main`'s `src/components/feature/code/ProtobufToJson.tsx`:
//! a `.proto` source typed or pasted into an editor, the messages and enums it
//! defines listed beside it, and for the one picked a sample JSON message with
//! every field at its default (an enum shown as its first value, with the
//! others as a hint). It is a `custom` Tool (ADR-0027), and it saves its
//! source, as `main` does.
//!
//! The source is read by `logic-parsers`, the crate that `main`'s `parsers`
//! wasm became (ADR-0035 §5), so a source that stops partway is an error and
//! a sample past the output limit is one too. `main` asks the wasm for the sample
//! by the message's name and the Tool asks for the message picked, so two
//! messages that share a name each have their own sample.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, and with it the
//! message picked, as `main` does. The source comes back from `localStorage`.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ProtobufToJson,
    extern "protobuf_to_json" fn ProtobufToJsonEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ProtobufToJsonEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::ProtobufToJson.tool().name.to_owned(),
        description: Some(ToolKey::ProtobufToJson.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Body {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod example;
mod reading;
mod view;

use view::Body;

#[cfg(test)]
mod tests;
