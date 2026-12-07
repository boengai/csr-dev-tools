//! The toolbar's two menus.

use dioxus::prelude::*;
use platform::ElementRef;
use platform::file::FileRef;
use ui::primitives::menu::{DropdownMenu, MenuItem};

use crate::files;
use crate::panels::{Panel, Panels};
use crate::session::Session;

/// An item that opens a panel, or closes it.
fn opens(panels: Panels, panel: Panel, label: &str, test_id: &str) -> MenuItem {
    MenuItem::new(label, move |()| panels.toggle(panel))
        .active(panels.open() == Some(panel))
        .test_id(test_id)
}

#[component]
pub(crate) fn ImportMenu() -> Element {
    let session = use_context::<Session>();
    let panels = use_context::<Panels>();
    let mut input = use_signal(|| None::<ElementRef>);
    let pick = MenuItem::new("Import JSON", move |()| {
        // Opened here, in the press's own handler, or the browser refuses.
        if let Some(input) = input.peek().as_ref()
            && let Err(error) = platform::file_input::open(input)
        {
            dioxus::logger::tracing::warn!("{error}");
        }
    })
    .test_id("import-json-btn");
    rsx! {
        DropdownMenu {
            label: "Import",
            test_id: "import-dropdown-btn",
            items: vec![
                opens(panels, Panel::ImportSql, "Import SQL", "import-sql-btn"),
                opens(
                    panels,
                    Panel::ImportJsonSchema,
                    "Import Schema",
                    "import-json-schema-btn",
                ),
                pick,
            ],
        }
        input {
            class: "hidden",
            r#type: "file",
            accept: ".json",
            "data-testid": "import-json-input",
            onmounted: move |event: MountedEvent| input.set(ElementRef::from_mounted(&event).ok()),
            onchange: move |event: FormEvent| {
                let picked = FileRef::from_change(&event).into_iter().next();
                // So that the same file can be picked again.
                if let Some(input) = input.peek().as_ref()
                    && let Err(error) = platform::file_input::clear(input)
                {
                    dioxus::logger::tracing::warn!("{error}");
                }
                if let Some(file) = picked {
                    files::import(file, session);
                }
            },
        }
    }
}

#[component]
pub(crate) fn ExportMenu() -> Element {
    let session = use_context::<Session>();
    let panels = use_context::<Panels>();
    let json = MenuItem::new("Export JSON", move |()| {
        files::export(&session.document.peek());
    })
    .test_id("export-json-btn");
    rsx! {
        DropdownMenu {
            label: "Export",
            test_id: "export-dropdown-btn",
            items: vec![
                opens(panels, Panel::ExportSql, "Export SQL", "export-sql-btn"),
                opens(panels, Panel::ExportMermaid, "Export Mermaid", "export-mermaid-btn"),
                opens(panels, Panel::ExportTypescript, "Export TS", "export-typescript-btn"),
                json,
            ],
        }
    }
}
