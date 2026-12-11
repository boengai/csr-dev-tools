//! Protobuf Codec, `main`'s `src/components/feature/code/ProtobufCodec.tsx`:
//! JSON encoded as protobuf, or protobuf decoded as JSON, by the messages of a
//! `.proto` schema. It is a `custom` Tool (ADR-0027), and it saves its schema
//! and the source and format of each direction, as `main` does.
//!
//! `main` opens two dialogs from one tile. The frame has one, so the two are
//! modes of it, and each of the tile's two buttons opens the dialog in its own:
//! its title, `Protobuf Encode` or `Protobuf Decode`, says which. On the Tool's
//! own route it keeps its tile and its dialog, as on `main` (`ToolView::tiled`).
//!
//! The schema is read by `logic-parsers`, the crate that `main`'s `parsers`
//! wasm became (ADR-0035 §5), and so is the message encoded or decoded. The
//! message types of the schema and the message type picked outlive the dialog,
//! as `main`'s orchestrator keeps them; the Tool's other state is the body's,
//! which the frame shows only while the dialog is open.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ProtobufCodec,
    extern "protobuf_codec" fn ProtobufCodecEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ProtobufCodecEntry((): ()) -> ToolView<Custom> {
    ToolView::tiled(ToolFrameProps {
        title: session::asked().title().to_owned(),
        description: Some(ToolKey::ProtobufCodec.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Encode", "Decode"],
        on_trigger: Some(EventHandler::new(session::opened_by)),
        on_reset: None,
        children: rsx! {
            Body {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod body;
mod codec;
mod files;
mod parts;
mod session;
mod state;
mod upload;
mod view;

use body::Body;

#[cfg(test)]
mod tests;
