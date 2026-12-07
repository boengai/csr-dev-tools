//! TypeScript Playground, `main`'s
//! `src/components/feature/code/TypescriptPlayground.tsx`: TypeScript in an
//! editor, its errors and warnings listed under it, and the JavaScript it
//! emits in a read-only editor beside it, with a button to copy that. It is a
//! `custom` Tool (ADR-0027), and it saves nothing, as `main` does.
//!
//! Both editors are Monaco's, made by the Monaco bridge (ADR-0033 §3), which
//! holds the compiler options, the markers and the emit. This Tool opens it with
//! the sample code, lists the markers it reports, asks for the emit when the
//! document has rested for 500 ms (and once when the editors open), and shows
//! the answer. The editors, and Monaco's two workers, go with the body: closing
//! the dialog or leaving the page takes them down.
//!
//! DIFFERENCES from `main` (each is in the port's PR too):
//!
//! - **Monaco that cannot load is said.** `main` leaves both `Loading editor...`
//!   skeletons up for ever, with `No errors` under them and a console error; here
//!   the skeletons go, the status slot shows the bridge's error, and the status
//!   region says nothing, since nothing was checked (`main` issue #863).
//! - **Monaco is self-hosted.** `main` loads 0.55.1 from jsdelivr; the bridge
//!   ships the same version from the page's own origin, workers included, so the
//!   Tool works under the post-migration CSP and offline once cached.
//! - **A failed emit is said in the status slot too.** `main` only toasts it and
//!   keeps `No errors`, though the worker that cannot emit is the one that checks
//!   the document; the next emit that ends clears it.
//! - **The JavaScript pane has no language service** (no hover, completion or
//!   diagnostics in it): the bridge starts one `ts.worker`, for the TypeScript
//!   editor alone (ADR-0033 §3).

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    TypescriptPlayground,
    extern "typescript_playground" fn TypescriptPlaygroundEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn TypescriptPlaygroundEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::TypescriptPlayground.tool().name.to_owned(),
        description: Some(ToolKey::TypescriptPlayground.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Playground {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod diagnostics;
mod emit;
mod playground;
mod sample;
mod view;

use playground::Playground;

#[cfg(test)]
mod tests;
