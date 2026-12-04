//! What the Tool draws, in the order `main` lays it out: the editor, the status,
//! then the prompt to load the example or, once there is a schema, the browser.

use dioxus::prelude::*;
use ui::components::button::{Button, ButtonSize};
use ui::components::code_field::CodeField;
use ui::components::schema_browser::SchemaBrowser;
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;

use crate::browse;
use crate::viewer::{Outcome, Schema};

mod detail;
mod kind;

use detail::TypeDetail;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    sdl: String,
    outcome: Outcome,
    fault: Option<String>,
    filter: String,
    selected: Option<String>,
    on_input: EventHandler<String>,
    on_example: EventHandler<()>,
    on_fault: EventHandler<String>,
    on_filter: EventHandler<String>,
    on_select: EventHandler<String>,
) -> Element {
    let error = fault.or(outcome.error);
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            // `main`'s `CodeInput` here has an `aria-label` and no label drawn: the
            // label stays, for assistive technology, and is hidden around the field.
            div { class: "flex min-h-0 w-full grow flex-col [&_label]:sr-only",
                CodeField {
                    label: "GraphQL SDL input",
                    name: "graphql-sdl-input",
                    placeholder: "Paste your GraphQL schema (SDL) here...",
                    value: sdl,
                    on_input,
                    on_fault,
                }
            }
            ToolStatus { error: error.clone() }
            if let Some(schema) = outcome.schema {
                Browser {
                    schema,
                    filter,
                    selected,
                    on_filter,
                    on_select,
                }
            } else if error.is_none() {
                div { class: "flex flex-col items-center gap-3 py-8 text-center",
                    p { class: "text-body-xs text-gray-500",
                        "Paste a GraphQL schema to explore its types and fields"
                    }
                    Button {
                        size: ButtonSize::Small,
                        on_click: move |()| on_example.call(()),
                        "Load Example Schema"
                    }
                }
            }
        }
    }
}

/// The list of types with its filter, and the type picked beside it. The pick
/// is a name the page keeps while the schema changes, so it holds as long as a
/// type of that name is there.
#[component]
fn Browser(
    schema: Schema,
    filter: String,
    selected: Option<String>,
    on_filter: EventHandler<String>,
    on_select: EventHandler<String>,
) -> Element {
    let types = &schema.0.types;
    let entries = browse::filtered(types, &filter)
        .into_iter()
        .map(kind::entry)
        .collect();
    let picked = selected
        .as_deref()
        .and_then(|name| types.iter().find(|info| info.name == name));
    let navigate = {
        let schema = schema.clone();
        move |reference: String| {
            if let Some(name) = browse::navigate(&schema.0.types, &reference) {
                on_select.call(name.to_owned());
            }
        }
    };
    rsx! {
        SchemaBrowser {
            filter: rsx! {
                TextField {
                    label: "",
                    aria_label: "Filter types",
                    name: "graphql-type-filter",
                    placeholder: "Filter types...",
                    value: filter,
                    on_input: on_filter,
                }
            },
            entries,
            selected: picked.map(|info| info.name.clone()),
            empty: "No types match filter",
            on_select,
            detail: match picked {
                Some(info) => rsx! {
                    TypeDetail { info: info.clone(), on_navigate: navigate }
                },
                None => rsx! {
                    p { class: "py-8 text-center text-body-xs text-gray-500",
                        "Select a type from the list to view details"
                    }
                },
            },
        }
    }
}

#[cfg(test)]
mod tests;
