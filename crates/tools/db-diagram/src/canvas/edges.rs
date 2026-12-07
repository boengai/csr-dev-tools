//! A relation: its path between two handles and its label, which opens a menu
//! to change or delete it.

use dioxus::prelude::*;
use logic_diagram::canvas::{handle_center, handle_edge};
use logic_diagram::geometry::{SmoothStep, relationship_path};
use logic_diagram::operations::relations::RelationPatch;
use logic_diagram::{FlowEdge, HandleKind, RelationKind};

use super::state::CanvasState;
use crate::session::Session;

const KINDS: [RelationKind; 3] = [
    RelationKind::OneToOne,
    RelationKind::OneToMany,
    RelationKind::ManyToMany,
];

/// The path between the two columns of a relation, or `None` while a table of
/// it is not measured.
fn path_of(state: &CanvasState, edge: &FlowEdge) -> Option<SmoothStep> {
    let flow = state.flow.read();
    let sizes = state.sizes.read();
    let end = |table: &str, column: &str, kind| {
        let node = flow.nodes.iter().find(|node| node.id == table)?;
        let row = node.columns.iter().position(|each| each.id == column)?;
        let size = *sizes.get(table)?;
        let at = state.place(table, node.position);
        let center = handle_center(at, size, node.columns.len(), row, kind);
        Some(handle_edge(center, kind))
    };
    let source = end(&edge.source, &edge.source_column_id, HandleKind::Source)?;
    let target = end(&edge.target, &edge.target_column_id, HandleKind::Target)?;
    Some(relationship_path(source, target))
}

#[component]
pub(super) fn Edge(edge: ReadSignal<FlowEdge>) -> Element {
    let state = use_context::<CanvasState>();
    let path = use_memo(move || path_of(&state, &edge.read()).map(|path| (path.path, path.label)));
    let mut hovered = use_signal(|| false);
    let Some((d, label)) = path() else {
        return rsx! {};
    };
    let hot = hovered();
    rsx! {
        svg { class: "pointer-events-none absolute top-0 left-0 size-px overflow-visible",
            g {
                class: "pointer-events-auto",
                onmouseenter: move |_| hovered.set(true),
                onmouseleave: move |_| hovered.set(false),
                path {
                    d: "{d}",
                    fill: "none",
                    stroke: "transparent",
                    stroke_width: "20",
                }
                path {
                    class: "transition-[opacity,stroke-dasharray] duration-200",
                    d: "{d}",
                    fill: "none",
                    stroke: "var(--color-primary)",
                    stroke_width: "2",
                    stroke_dasharray: if hot { "6 0" } else { "6 4" },
                    opacity: if hot { "1" } else { "0.5" },
                }
            }
        }
        div {
            class: "absolute top-0 left-0 z-1 w-max cursor-default transition-opacity duration-200",
            class: if !hot { "opacity-80" },
            transform: "translate(-50%, -50%) translate({label.x}px, {label.y}px)",
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onpointerdown: move |event| event.stop_propagation(),
            ondoubleclick: move |event| event.stop_propagation(),
            Label {
                id: edge.read().id.clone(),
                kind: edge.read().relation_type.clone(),
            }
        }
    }
}

#[component]
fn Label(id: String, kind: RelationKind) -> Element {
    let session = use_context::<Session>();
    let mut open = use_signal(|| false);
    let delete = {
        let id = id.clone();
        move |_| {
            open.set(false);
            session.edit(|editor| editor.delete_relation(&id));
        }
    };
    rsx! {
        button {
            class: "cursor-pointer rounded bg-black px-2 py-0.5 text-xs font-bold text-white transition-colors hover:bg-gray-900",
            r#type: "button",
            "data-testid": "edge-label-{id}",
            onclick: move |_| open.toggle(),
            "{kind.as_str()}"
        }
        if open() {
            div { class: "absolute top-full left-1/2 z-50 mt-1 -translate-x-1/2 rounded border border-gray-700 bg-gray-800 shadow-lg",
                for choice in KINDS {
                    button {
                        key: "{choice.as_str()}",
                        class: "block w-full cursor-pointer px-3 py-1 text-xs transition-colors hover:bg-gray-700 data-[state=active]:text-primary data-[state=inactive]:text-gray-300",
                        r#type: "button",
                        "data-state": if choice == kind { "active" } else { "inactive" },
                        onclick: {
                            let id = id.clone();
                            let choice = choice.clone();
                            move |_| {
                                open.set(false);
                                let patch = RelationPatch {
                                    kind: Some(choice.clone()),
                                    ..RelationPatch::default()
                                };
                                session.edit(|editor| editor.update_relation(&id, patch));
                            }
                        },
                        "{choice.as_str()}"
                    }
                }
                button {
                    class: "block w-full cursor-pointer border-t border-gray-700 px-3 py-1 text-xs text-error transition-colors hover:bg-gray-700",
                    r#type: "button",
                    onclick: delete,
                    "Delete"
                }
            }
        }
    }
}
