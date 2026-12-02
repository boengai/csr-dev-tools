//! HTTP Status Codes, `main`'s `src/components/feature/data/HttpStatusCodes.tsx`:
//! a table of status codes, searched by what is typed and narrowed to one
//! class of them. It is a `custom` Tool (ADR-0027), so it is built by hand
//! inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

mod browser;
mod form;
mod view;

use browser::Browser;

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    HttpStatusCodes,
    extern "http_status_codes" fn HttpStatusCodesEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HttpStatusCodesEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::HttpStatusCodes.tool().name.to_owned(),
        description: Some(ToolKey::HttpStatusCodes.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Browse"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Browser {}
        },
    })
}

#[cfg(test)]
mod tests;
