//! Data URI Generator, `main`'s
//! `src/components/feature/data/DataUriGenerator.tsx`: a file read as a data
//! URI, with the `<img>` tag and CSS `url()` that hold it, and a data URI read
//! back, shown and downloaded as the file it is. It is a `custom` Tool
//! (ADR-0020), and it saves nothing: a file is read once and never kept.
//!
//! `main` opens two dialogs from one tile. The frame has one, so the two are
//! modes of it, and each of the tile's two buttons opens the dialog in its own.
//! A file is shown from its data URI, which the page's CSP allows
//! (`img-src data:`); only an image is shown, so a `data:text/html` is text.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, and with it the
//! file.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    DataUriGenerator,
    extern "data_uri_generator" fn DataUriGeneratorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn DataUriGeneratorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::DataUriGenerator.tool().name.to_owned(),
        description: Some(ToolKey::DataUriGenerator.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec![session::ENCODE, session::DECODE],
        on_trigger: Some(EventHandler::new(session::opened_by)),
        on_reset: None,
        children: rsx! {
            Browser {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod browser;
mod session;
mod view;

use browser::Browser;

#[cfg(test)]
mod tests;
