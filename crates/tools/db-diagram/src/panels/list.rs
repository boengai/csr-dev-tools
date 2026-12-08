//! The saved diagrams, newest first: open, rename, delete, or start another.

use dioxus::prelude::*;
use logic_diagram::{DiagramEditor, DiagramIndexEntry, relative_time};
use ui::components::button::{Button, ButtonSize, ButtonVariant};

use super::Title;
use crate::field::Field;
use crate::session::Session;

#[component]
pub(crate) fn ListPanel() -> Element {
    let session = use_context::<Session>();
    // The id being renamed and what is typed for it.
    let renaming = use_signal(|| None::<(String, String)>);
    let index = session.index.read();
    rsx! {
        div {
            class: "flex w-72 shrink-0 flex-col border-l border-gray-800 bg-gray-950",
            "data-testid": "diagram-list-panel",
            Title { title: "Diagrams" }
            div { class: "border-b border-gray-800 px-3 py-2",
                Button {
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Small,
                    block: true,
                    test_id: "new-diagram-btn",
                    on_click: move |()| session.navigate(DiagramEditor::new_diagram),
                    "+ New Diagram"
                }
            }
            div { class: "flex-1 overflow-auto",
                if index.is_empty() {
                    div { class: "px-3 py-4 text-center text-xs text-gray-500", "No saved diagrams" }
                } else {
                    for entry in index.iter() {
                        Item {
                            key: "{entry.id}",
                            entry: entry.clone(),
                            renaming,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Item(entry: DiagramIndexEntry, renaming: Signal<Option<(String, String)>>) -> Element {
    let session = use_context::<Session>();
    let mut renaming = renaming;
    let current = session.document.read().diagram_id.as_deref() == Some(entry.id.as_str());
    let typed = renaming()
        .filter(|(id, _)| *id == entry.id)
        .map(|(_, name)| name);
    let (id, name) = (entry.id.clone(), entry.name.clone());
    let delete = {
        let id = id.clone();
        move |_| {
            let question = "Delete this diagram? This cannot be undone.";
            if platform::prompt::confirm(question).unwrap_or_default() {
                session.navigate(|editor| editor.delete_diagram(&id));
            }
        }
    };
    rsx! {
        div {
            class: "flex items-center gap-2 border-b border-gray-800 px-3 py-2 transition-colors hover:bg-gray-900",
            class: if current { "bg-gray-800" },
            "data-testid": "diagram-item-{id}",
            if let Some(value) = typed {
                div { class: "flex-1",
                    Rename { id: id.clone(), value, renaming }
                }
            } else {
                button {
                    class: "flex-1 cursor-pointer text-left",
                    r#type: "button",
                    onclick: {
                        let id = id.clone();
                        move |_| session.navigate(|editor| editor.load_diagram(&id))
                    },
                    div { class: "w-40 truncate text-xs font-medium text-white", "{entry.name}" }
                    div { class: "text-[10px] text-gray-500",
                        "{relative_time(&entry.updated_at, crate::adapters::now())} · {entry.table_count} tables"
                    }
                }
            }
            button {
                class: "cursor-pointer text-[10px] text-gray-500 hover:text-primary",
                r#type: "button",
                title: "Rename",
                onclick: move |_| renaming.set(Some((id.clone(), name.clone()))),
                "Rename"
            }
            button {
                class: "cursor-pointer text-[10px] text-gray-500 hover:text-error",
                r#type: "button",
                title: "Delete",
                onclick: delete,
                "Delete"
            }
        }
    }
}

#[component]
fn Rename(id: String, value: String, renaming: Signal<Option<(String, String)>>) -> Element {
    let session = use_context::<Session>();
    let mut renaming = renaming;
    let editing = id.clone();
    rsx! {
        Field {
            name: "diagram-name",
            label: "Diagram name",
            value,
            focused: true,
            on_input: move |typed| renaming.set(Some((editing.clone(), typed))),
            on_commit: move |()| {
                let held = renaming.peek().clone().filter(|(held, _)| *held == id);
                if let Some((id, name)) = held {
                    renaming.set(None);
                    session.navigate(|editor| editor.rename_diagram(&id, &name));
                }
            },
            on_cancel: move |()| renaming.set(None),
        }
    }
}
