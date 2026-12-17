//! The row above the canvas: the diagram's name, the table buttons, the import
//! and export menus, DBML, and what is wrong with the saving.

use dioxus::prelude::*;
use logic_diagram::geometry::TOOLBAR_FIT_PADDING;
use logic_diagram::operations::tables::NewTable;
use logic_diagram::{StorageStatus, grid_positions};
use ui::components::button::{Button, ButtonSize, ButtonVariant};

use crate::canvas::CanvasState;
use crate::field::Field;
use crate::icons::ListIcon;
use crate::menus::{ExportMenu, ImportMenu};
use crate::panels::{Panel, Panels};
use crate::session::Session;

/// Lays every table out in a grid.
fn rearrange(session: Session) {
    let order = session.document.peek().table_order.clone();
    for (id, place) in order.iter().zip(grid_positions(order.len())) {
        session.edit(|editor| editor.move_table(id, place));
    }
}

#[component]
pub(crate) fn Toolbar() -> Element {
    let session = use_context::<Session>();
    let canvas = use_context::<CanvasState>();
    let panels = use_context::<Panels>();
    let pressed = |panel| {
        if panels.open() == Some(panel) {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Default
        }
    };
    let add = move |()| {
        session.edit(|editor| {
            editor.add_table(NewTable {
                name: "new_table".to_owned(),
                position: None,
            });
        });
    };
    rsx! {
        div { class: "flex shrink-0 flex-wrap items-center gap-2 border-b border-gray-800 bg-gray-950 px-3 py-2",
            Button {
                variant: pressed(Panel::DiagramList),
                size: ButtonSize::Small,
                aria_label: "Toggle diagram list",
                test_id: "diagrams-btn",
                icon: rsx! {
                    ListIcon {}
                },
                on_click: move |()| panels.toggle(Panel::DiagramList),
            }
            DiagramName {}
            div { class: "mx-1 h-4 w-px bg-gray-700" }
            Button {
                variant: ButtonVariant::Primary,
                size: ButtonSize::Small,
                test_id: "add-table-btn",
                on_click: add,
                "+ Add Table"
            }
            Button {
                size: ButtonSize::Small,
                test_id: "rearrange-btn",
                on_click: move |()| rearrange(session),
                "Rearrange"
            }
            Button {
                size: ButtonSize::Small,
                test_id: "fit-view-btn",
                on_click: move |()| canvas.fit(TOOLBAR_FIT_PADDING),
                "Fit View"
            }
            div { class: "mx-1 h-4 w-px bg-gray-700" }
            ImportMenu {}
            ExportMenu {}
            Button {
                variant: pressed(Panel::Dbml),
                size: ButtonSize::Small,
                test_id: "dbml-btn",
                on_click: move |()| panels.toggle(Panel::Dbml),
                "DBML"
            }
            Storage {}
        }
    }
}

/// The diagram's name, which a click turns into a field.
#[component]
fn DiagramName() -> Element {
    let session = use_context::<Session>();
    // `Some` while the name is being edited.
    let mut draft = use_signal(|| None::<String>);
    let commit = move |()| {
        let Some(typed) = draft.write().take() else {
            return;
        };
        let typed = typed.trim();
        if !typed.is_empty() && typed != session.document.peek().diagram_name {
            session.edit(|editor| editor.set_diagram_name(typed));
        }
    };
    let Some(value) = draft() else {
        let name = session.document.read().diagram_name.clone();
        return rsx! {
            button {
                class: "max-w-[200px] cursor-pointer truncate text-xs font-bold text-white hover:text-primary",
                r#type: "button",
                "data-testid": "diagram-name",
                onclick: move |_| draft.set(Some(session.document.peek().diagram_name.clone())),
                "{name}"
            }
        };
    };
    rsx! {
        Field {
            name: "diagram-name",
            label: "Diagram name",
            value,
            on_input: move |typed| draft.set(Some(typed)),
            on_commit: commit,
            on_cancel: move |()| draft.set(None),
        }
    }
}

/// Why the diagram is not being saved. It stays while it lasts: a toast would
/// come back with every autosave.
#[component]
pub(crate) fn Storage() -> Element {
    let message = match (use_context::<Session>().status)() {
        StorageStatus::Ok => return rsx! {},
        StorageStatus::Full => {
            "Browser storage is full — recent changes are not saved. Delete old diagrams or use Export → JSON."
        }
        StorageStatus::Unavailable => {
            "Browser storage is unavailable — changes are not being saved. Use Export → JSON to keep your work."
        }
    };
    rsx! {
        p {
            class: "ml-auto max-w-md rounded border border-error/40 bg-error/10 px-2 py-1 text-xs text-error",
            role: "alert",
            "data-testid": "diagram-storage-status",
            "{message}"
        }
    }
}
