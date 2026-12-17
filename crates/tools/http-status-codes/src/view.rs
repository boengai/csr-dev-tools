//! What the Tool draws, part by part, in the order `main` lays them out.

use dioxus::prelude::*;
use logic_http_status_codes::{Category, Status};
use ui::components::text_field::TextField;
use ui::components::toggle_button::{ToggleButton, ToggleVariant};

use crate::form::Form;

/// The whole Tool for a form, in `main`'s order. What the visitor does is told
/// to the handlers, and the owner gives back a new form.
#[component]
pub(crate) fn Screen(
    form: Form,
    on_query: EventHandler<String>,
    on_category: EventHandler<Option<Category>>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            TextField {
                label: "Search",
                name: "status-search",
                placeholder: "Search by code, name, or description...",
                value: form.query().to_owned(),
                on_input: move |value| on_query.call(value),
            }
            Filters {
                selected: form.category(),
                on_pick: move |category| on_category.call(category),
            }
            Rows { rows: form.rows(), sectioned: form.category().is_none() }
        }
    }
}

/// The class buttons, All first: what each says and the class it picks.
const FILTERS: [(&str, Option<Category>); 6] = [
    ("All", None),
    (
        Category::Informational.short(),
        Some(Category::Informational),
    ),
    (Category::Success.short(), Some(Category::Success)),
    (Category::Redirection.short(), Some(Category::Redirection)),
    (Category::ClientError.short(), Some(Category::ClientError)),
    (Category::ServerError.short(), Some(Category::ServerError)),
];

/// What the list says when no row is found.
const NO_MATCH: &str = "No matching status codes";

/// The row of class buttons, the one of the class shown pressed.
#[component]
fn Filters(selected: Option<Category>, on_pick: EventHandler<Option<Category>>) -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (label, category) in FILTERS {
                ToggleButton {
                    key: "{label}",
                    pressed: selected == category,
                    variant: ToggleVariant::Subtle,
                    on_click: move |()| on_pick.call(category),
                    "{label}"
                }
            }
        }
    }
}

/// The rows found, each a card. With every class shown, a heading of the
/// class goes before the first row of each.
#[component]
fn Rows(rows: Vec<&'static Status>, sectioned: bool) -> Element {
    rsx! {
        div { class: "flex max-h-[400px] flex-col gap-2 overflow-auto",
            if rows.is_empty() {
                p { class: "text-body-sm text-gray-500", "{NO_MATCH}" }
            }
            for (at, row) in rows.iter().enumerate() {
                div { key: "{row.code}",
                    if sectioned
                        && at.checked_sub(1).is_none_or(|before| rows[before].category != row.category)
                    {
                        Heading { category: row.category, spaced: at > 0 }
                    }
                    Card { row: *row }
                }
            }
        }
    }
}

/// What a class is drawn in: its heading and the codes of its rows.
const fn tint(category: Category) -> &'static str {
    match category {
        Category::Informational => "text-gray-400",
        Category::Success => "text-success",
        Category::Redirection => "text-info",
        Category::ClientError => "text-warning",
        Category::ServerError => "text-error",
    }
}

/// The heading that starts a class in the list.
#[component]
fn Heading(category: Category, spaced: bool) -> Element {
    let spacing = if spaced { "mt-3 " } else { "" };
    rsx! {
        p { class: "{spacing}mb-2 border-b border-gray-800 pb-1 text-body-xs font-medium {tint(category)}",
            "{category.label()}"
        }
    }
}

/// One status code: its number and name, what it means and where it is used.
#[component]
fn Card(row: &'static Status) -> Element {
    rsx! {
        div { class: "rounded border border-gray-800 bg-gray-950 p-3",
            div { class: "flex items-baseline gap-2",
                span { class: "font-mono text-body-lg font-bold {tint(row.category)}",
                    "{row.code}"
                }
                span { class: "text-body-sm font-medium text-gray-200", "{row.name}" }
            }
            p { class: "mt-1 text-body-xs text-gray-400", "{row.description}" }
            p { class: "mt-1 text-body-xs text-gray-500", "💡 {row.use_case}" }
        }
    }
}

#[cfg(test)]
mod tests;
