//! A table on the canvas: its frame, which moves, and its card, which is drawn
//! again only when the table changes.

use dioxus::prelude::*;
use logic_diagram::{FlowNode, TableColumn};

use super::columns::Columns;
use super::input::Target;
use super::state::CanvasState;
use crate::field::Field;
use crate::icons::CrossIcon;
use crate::session::Session;

#[component]
pub(super) fn NodeFrame(node: ReadSignal<FlowNode>) -> Element {
    let state = use_context::<CanvasState>();
    let id = use_hook(|| node.peek().id.clone());
    let place = use_memo({
        let id = id.clone();
        move || state.place(&id, node.read().position)
    });
    let selected = use_memo({
        let id = id.clone();
        move || state.selected.read().as_deref() == Some(id.as_str())
    });
    let (at, node) = (place(), node.read());
    let measured = id.clone();
    rsx! {
        div {
            class: "absolute top-0 left-0 w-max cursor-grab",
            // As React Flow marks a node.
            role: "group",
            "aria-roledescription": "node",
            transform: "translate({at.x}px, {at.y}px)",
            z_index: if selected() { "1000" } else { "2" },
            onpointerdown: {
                let id = id.clone();
                move |event| state.press(&event, Target::Node(id.clone()))
            },
            ondoubleclick: move |event| event.stop_propagation(),
            onresize: move |event| {
                if let Ok(size) = event.get_border_box_size() {
                    state
                        .measure(
                            &measured,
                            |node| {
                                node.width = size.width;
                                node.height = size.height;
                            },
                        );
                }
            },
            TableCard {
                id: id.clone(),
                name: node.table_name.clone(),
                columns: node.columns.clone(),
            }
        }
    }
}

#[component]
pub(crate) fn TableCard(id: String, name: String, columns: Vec<TableColumn>) -> Element {
    let state = use_context::<CanvasState>();
    let session = use_context::<Session>();
    let add = {
        let id = id.clone();
        move |()| {
            session.edit(|editor| {
                editor.add_column(&id, new_column());
            });
        }
    };
    rsx! {
        div {
            class: "min-w-[220px] rounded-lg border border-gray-800 bg-gray-950 shadow-lg",
            "data-testid": "table-node-{id}",
            div {
                class: "flex items-center justify-between rounded-t-lg border-b border-gray-800 bg-gray-900 px-3 py-2",
                onresize: {
                    let id = id.clone();
                    move |event: ResizeEvent| {
                        if let Ok(size) = event.get_border_box_size() {
                            state.measure(&id, |node| node.header = size.height);
                        }
                    }
                },
                TableName { id: id.clone(), name: name.clone() }
                button {
                    class: "ml-2 cursor-pointer text-gray-500 hover:text-error",
                    r#type: "button",
                    "aria-label": "Delete table {name}",
                    title: "Delete table",
                    onclick: {
                        let id = id.clone();
                        move |_| session.edit(|editor| editor.delete_table(&id))
                    },
                    CrossIcon { size: 14 }
                }
            }
            Columns { table: id.clone(), columns }
            ui::components::button::Button {
                variant: ui::components::button::ButtonVariant::Text,
                size: ui::components::button::ButtonSize::Small,
                block: true,
                test_id: "add-column-btn-{id}",
                on_click: add,
                "+ Add Column"
            }
        }
    }
}

fn new_column() -> TableColumn {
    let mut column = logic_diagram::default_column(
        "column",
        false,
        &mut logic_diagram::SequentialMinters::default(),
    );
    // The editor gives it its own id.
    column.column_type = logic_diagram::ColumnType::Text;
    column
}

/// The table's name, which a click turns into a field.
#[component]
fn TableName(id: String, name: String) -> Element {
    let session = use_context::<Session>();
    // `Some` while the name is being edited.
    let mut draft = use_signal(|| None::<String>);
    let commit = {
        let name = name.clone();
        move |()| {
            let Some(typed) = draft.write().take() else {
                return;
            };
            let typed = typed.trim();
            if !typed.is_empty() && typed != name {
                session.edit(|editor| editor.rename_table(&id, typed));
            }
        }
    };
    let Some(value) = draft() else {
        let shown = name.clone();
        return rsx! {
            ui::components::button::Button {
                variant: ui::components::button::ButtonVariant::Text,
                size: ui::components::button::ButtonSize::Small,
                on_click: move |()| draft.set(Some(name.clone())),
                span { class: "font-bold", "🗄️ {shown}" }
            }
        };
    };
    rsx! {
        Field {
            name: "table-name",
            label: "Table name",
            value,
            focused: true,
            on_input: move |typed| draft.set(Some(typed)),
            on_commit: commit,
            on_cancel: move |()| draft.set(None),
        }
    }
}
