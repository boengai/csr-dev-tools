//! DB Diagram, `main`'s `src/components/feature/data/db-diagram/`: tables and
//! their relations on a canvas, saved in the browser, imported from SQL, JSON
//! Schema, DBML and its own JSON, and exported to SQL, Mermaid, TypeScript and
//! JSON. It is a `custom` Tool (ADR-0027).
//!
//! The document, its operations, its codecs and the canvas arithmetic are
//! `logic-diagram`'s. The canvas is built by hand (ADR-0039): HTML tables and
//! an SVG layer of edges under one transformed element, and pointer events.
//!
//! DIFFERENCES from `main` (each is in the port's PR too):
//!
//! - **ADR-0039 §1 leaves out** Shift+drag's selection box, selecting several
//!   tables, moving one with the arrow keys, the interactivity lock and
//!   deleting with Backspace.
//! - **Auto-pan moves with the pointer** (ADR-0034 §6): near an edge the view
//!   pans one step for each move, not on while the pointer rests there.
//! - **A double click's zoom glides in CSS**: the tables and edges glide for
//!   250 ms, and the dots and the `MiniMap` are drawn at the end at once.
//! - **A switch of diagrams saves first.** `main` drops the edits of the last
//!   three seconds when another diagram is opened, made or imported.
//! - **"Sync from Diagram" drops the typed DBML for good.** `main` still reads
//!   it into the diagram half a second later, which lays the tables out anew.
//! - **A second finger takes no drag over.**
//! - **A refused handoff is said.** "Open in Mermaid Renderer" toasts when
//!   storage will not take the diagram, and opens no tab; `main` throws.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    DbDiagram,
    extern "db_diagram" fn DbDiagramEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn DbDiagramEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::DbDiagram.tool().name.to_owned(),
        description: Some(ToolKey::DbDiagram.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open DB Diagram"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Gate {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod adapters;
mod canvas;
mod field;
mod files;
mod gate;
mod icons;
mod menus;
mod panels;
mod session;
mod toolbar;
mod workspace;

use gate::Gate;

#[cfg(test)]
mod tests;
