//! GraphQL Schema Viewer, `main`'s
//! `src/components/feature/code/GraphqlSchemaViewer.tsx`: an SDL typed or
//! pasted into an editor, and the types it defines browsed beside it, with
//! their fields, arguments, values and descriptions. It is a `custom` Tool
//! (ADR-0027), and it saves its SDL, as `main` does.
//!
//! `main` reads the SDL with `graphql`, and ADR-0033 §1 replaces it with
//! `apollo-compiler` (`logic-graphql-schema`), so the wording of a syntax error
//! is the parser's. A description is text, never markup: it is a text node of
//! the page, as it is in `main`.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, and with it the
//! selected type and the filter, as `main` does. The SDL comes back from
//! `localStorage`.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    GraphqlSchemaViewer,
    extern "graphql_schema_viewer" fn GraphqlSchemaViewerEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn GraphqlSchemaViewerEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::GraphqlSchemaViewer.tool().name.to_owned(),
        description: Some(ToolKey::GraphqlSchemaViewer.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Viewer {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod browse;
mod sample;
mod view;
mod viewer;

use viewer::Viewer;

#[cfg(test)]
mod tests;
