//! The dialog that picks the Tool of an empty widget, `main`'s
//! `SelectAppDialog`.

use dioxus::prelude::*;
use registry::{CATEGORY_ORDER, Category, TOOLS, Tool};

use super::layout::Dashboard;
use super::widgets::WIDGETS;
use crate::primitives::dialog::Dialog;

/// The Tools of a category whose name or key holds `query`, which is trimmed
/// and in lower case.
pub(super) fn matching(category: Category, query: &str) -> Vec<&'static Tool> {
    TOOLS
        .iter()
        .filter(|tool| tool.category == category)
        .filter(|tool| {
            tool.name.to_lowercase().contains(query) || tool.key.as_str().contains(query)
        })
        .collect()
}

/// Open while `position` names the widget to fill.
#[component]
pub(super) fn Picker(
    dashboard: Dashboard,
    position: Option<u32>,
    on_dismiss: EventHandler<()>,
) -> Element {
    // Kept here, above the dialog, so the search is still there when it is
    // opened again, as on `main`.
    let search = use_signal(String::new);
    // The widget last asked for, so the title stays while the dialog fades.
    let mut last = use_signal(|| 0_u32);
    if let Some(position) = position
        && *last.peek() != position
    {
        last.set(position);
    }
    let number = last() + 1;
    rsx! {
        Dialog {
            open: position.is_some(),
            title: "Select App for Widget#{number}",
            autofocus_field: true,
            on_close_request: on_dismiss,
            Choices {
                dashboard,
                search,
                on_pick: move |tool| {
                    if let Some(position) = position {
                        dashboard.set(position, Some(tool));
                        on_dismiss.call(());
                    }
                },
            }
        }
    }
}

#[component]
fn Choices(
    dashboard: Dashboard,
    mut search: Signal<String>,
    on_pick: EventHandler<registry::ToolKey>,
) -> Element {
    let query = search.read().trim().to_lowercase();
    let groups: Vec<(Category, Vec<&Tool>)> = CATEGORY_ORDER
        .into_iter()
        .map(|category| (category, matching(category, &query)))
        .filter(|(_, tools)| !tools.is_empty())
        .collect();
    // The widget each Tool on the dashboard is in.
    let taken: Vec<_> = (0..WIDGETS)
        .filter_map(|position| Some((dashboard.tool_at(position)?, position + 1)))
        .collect();
    rsx! {
        div { class: "mb-4",
            input {
                class: "w-full rounded-md border border-gray-800 bg-gray-950 px-3 py-2 text-body-sm text-white placeholder:text-gray-500 focus:border-primary focus:outline-none",
                r#type: "text",
                autofocus: true,
                placeholder: "Search tools...",
                value: "{search}",
                oninput: move |event| search.set(event.value()),
            }
        }
        if groups.is_empty() {
            p { class: "py-8 text-center text-body-sm text-gray-500",
                "No tools found for \"{search}\""
            }
        } else {
            div { class: "columns-1 gap-x-6 tablet:columns-2 laptop:columns-3",
                for (category, tools) in groups {
                    div {
                        key: "{category.as_str()}",
                        class: "mb-4 break-inside-avoid",
                        span { class: "block px-2 pb-1 text-[0.6rem] tracking-[0.12em] text-gray-400 uppercase",
                            "{category.as_str()}"
                        }
                        ul { class: "flex flex-col gap-1",
                            for tool in tools {
                                Choice {
                                    key: "{tool.key.as_str()}",
                                    tool: tool.key,
                                    widget: taken.iter().find(|(key, _)| *key == tool.key).map(|(_, widget)| *widget),
                                    on_pick,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Choice(
    tool: registry::ToolKey,
    widget: Option<u32>,
    on_pick: EventHandler<registry::ToolKey>,
) -> Element {
    let entry = tool.tool();
    rsx! {
        li {
            button {
                class: "flex w-full cursor-pointer items-center justify-between rounded p-2 text-left hover:bg-primary/30 disabled:pointer-events-none disabled:opacity-50",
                r#type: "button",
                disabled: widget.is_some(),
                onclick: move |_| on_pick.call(tool),
                span {
                    span { class: "mr-2", "{entry.emoji}" }
                    "{entry.name}"
                }
                if let Some(widget) = widget {
                    span { class: "text-xs rounded bg-secondary px-1 text-white", "#{widget}" }
                }
            }
        }
    }
}
