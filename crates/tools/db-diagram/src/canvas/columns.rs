//! A table's column rows: name, type, constraints, delete, and the two handles.

use dioxus::prelude::*;
use logic_diagram::canvas::HandleId;
use logic_diagram::operations::columns::{ColumnPatch, ConstraintPatch};
use logic_diagram::{ColumnType, HandleKind, TableColumn};
use ui::primitives::select::{Select, SelectOption, SelectSize};

use super::input::Target;
use super::state::CanvasState;
use crate::field::Field;
use crate::icons::CrossIcon;
use crate::session::Session;

#[component]
pub(super) fn Columns(table: String, columns: Vec<TableColumn>) -> Element {
    let state = use_context::<CanvasState>();
    let measured = table.clone();
    rsx! {
        div {
            class: "relative flex flex-col",
            onresize: move |event: ResizeEvent| {
                if let Ok(size) = event.get_border_box_size() {
                    state.measure(&measured, |node| node.rows = size.height);
                }
            },
            for (index, column) in columns.into_iter().enumerate() {
                Row {
                    key: "{column.id}",
                    table: table.clone(),
                    column,
                    number: index + 1,
                }
            }
        }
    }
}

#[component]
fn Row(table: String, column: TableColumn, number: usize) -> Element {
    let session = use_context::<Session>();
    let ids = (table.clone(), column.id.clone());
    let change = use_callback(move |patch: ColumnPatch| {
        session.edit(|editor| editor.update_column(&ids.0, &ids.1, patch));
    });
    let handle = |kind| HandleId {
        table: table.clone(),
        column: column.id.clone(),
        kind,
    };
    rsx! {
        div { class: "group relative flex items-center border-b border-gray-800 px-1 py-1",
            ColumnHandle { id: handle(HandleKind::Target), number }
            div { class: "flex flex-1 items-center gap-1 pr-2 pl-2",
                div { class: "min-w-45",
                    Field {
                        name: "column-name-{column.id}",
                        label: "Column {number} name",
                        value: column.name.clone(),
                        on_input: move |name| {
                            change
                                .call(ColumnPatch {
                                    name: Some(name),
                                    ..ColumnPatch::default()
                                });
                        },
                    }
                }
                TypeSelect {
                    column_type: column.column_type.clone(),
                    number,
                    on_change: change,
                }
                Constraints { column: column.clone(), on_change: change }
                button {
                    class: "ml-auto cursor-pointer text-gray-600 opacity-0 transition-opacity group-hover:opacity-100 hover:text-error focus-visible:opacity-100",
                    r#type: "button",
                    "aria-label": "Delete column {number}",
                    title: "Delete column",
                    onclick: {
                        let (table, column) = (table.clone(), column.id.clone());
                        move |_| session.edit(|editor| editor.delete_column(&table, &column))
                    },
                    CrossIcon { size: 12 }
                }
            }
            ColumnHandle { id: handle(HandleKind::Source), number }
        }
    }
}

/// The column's type. A press and a click in it, and in its open list, stay
/// here: they do not drag the table.
#[component]
fn TypeSelect(column_type: ColumnType, number: usize, on_change: Callback<ColumnPatch>) -> Element {
    let options = use_hook(|| {
        ColumnType::ALL
            .iter()
            .map(|each| SelectOption::new(each.as_str(), each.as_str()))
            .collect::<Vec<_>>()
    });
    rsx! {
        div {
            class: "min-w-30",
            onpointerdown: move |event| event.stop_propagation(),
            Select {
                aria_label: "Column {number} type",
                size: SelectSize::Compact,
                options,
                value: Some(column_type.as_str().to_owned()),
                on_change: move |chosen: String| {
                    on_change
                        .call(ColumnPatch {
                            column_type: Some(ColumnType::from_text(&chosen)),
                            ..ColumnPatch::default()
                        });
                },
            }
        }
    }
}

#[component]
fn Constraints(column: TableColumn, on_change: Callback<ColumnPatch>) -> Element {
    let held = &column.constraints;
    let toggle = move |patch: ConstraintPatch| {
        on_change.call(ColumnPatch {
            constraints: Some(patch),
            ..ColumnPatch::default()
        });
    };
    let (primary, foreign, nullable, unique) = (
        held.is_primary_key,
        held.is_foreign_key,
        held.is_nullable,
        held.is_unique,
    );
    rsx! {
        div { class: "flex gap-0.5",
            Toggle {
                active: primary,
                color: "data-[state=active]:bg-warning/15 data-[state=active]:text-warning data-[state=active]:ring-1 data-[state=active]:ring-warning/30",
                text: "PK",
                name: "Primary key",
                on_click: move |()| toggle(ConstraintPatch {
                    is_primary_key: Some(!primary),
                    ..ConstraintPatch::default()
                }),
            }
            Toggle {
                active: foreign,
                color: "data-[state=active]:bg-info/15 data-[state=active]:text-info data-[state=active]:ring-1 data-[state=active]:ring-info/30",
                text: "FK",
                name: "Foreign key",
                on_click: move |()| toggle(ConstraintPatch {
                    is_foreign_key: Some(!foreign),
                    ..ConstraintPatch::default()
                }),
            }
            Toggle {
                active: !nullable,
                color: "data-[state=active]:bg-error/15 data-[state=active]:text-error data-[state=active]:ring-1 data-[state=active]:ring-error/30",
                text: "NN",
                name: "Not null",
                on_click: move |()| toggle(ConstraintPatch {
                    is_nullable: Some(!nullable),
                    ..ConstraintPatch::default()
                }),
            }
            Toggle {
                active: unique,
                color: "data-[state=active]:bg-success/15 data-[state=active]:text-success data-[state=active]:ring-1 data-[state=active]:ring-success/30",
                text: "UQ",
                name: "Unique",
                on_click: move |()| toggle(ConstraintPatch {
                    is_unique: Some(!unique),
                    ..ConstraintPatch::default()
                }),
            }
        }
    }
}

#[component]
fn Toggle(
    active: bool,
    color: &'static str,
    text: &'static str,
    name: &'static str,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: "cursor-pointer rounded px-1 py-0.5 text-[10px] leading-none font-bold transition-colors {color}",
            r#type: "button",
            "aria-label": name,
            "aria-pressed": "{active}",
            "data-state": if active { "active" } else { "inactive" },
            title: name,
            onclick: move |_| on_click.call(()),
            "{text}"
        }
    }
}

/// The dot a relation is dragged from and to: a target on the left of a row, a
/// source on the right.
#[component]
fn ColumnHandle(id: HandleId, number: usize) -> Element {
    let state = use_context::<CanvasState>();
    let (kind, side) = match id.kind {
        HandleKind::Target => ("target", "-left-[5px]"),
        HandleKind::Source => ("source", "-right-[5px]"),
    };
    let pressed = id.clone();
    rsx! {
        div {
            class: "absolute top-1/2 size-[10px] -translate-y-1/2 cursor-crosshair rounded-full border-2 border-gray-600 bg-gray-400 {side}",
            role: "button",
            "aria-label": "Column {number} {kind} handle",
            onpointerdown: move |event| state.press(&event, Target::Handle(pressed.clone())),
            onclick: move |_| state.click_handle(id.clone()),
        }
    }
}
