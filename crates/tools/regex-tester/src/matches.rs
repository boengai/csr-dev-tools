//! The match list, `main`'s `MatchDetails`: a card per match, a page of them
//! at a time.

use std::rc::Rc;

use dioxus::prelude::*;
use logic_regex::Match;
use ui::components::button::{Button, ButtonVariant};

use crate::session::{Found, PAGE_SIZE};

/// What the button under a page of `limit` cards says, or `None` when all
/// `count` are drawn.
pub(crate) fn more(count: usize, limit: usize) -> Option<String> {
    let hidden = count.checked_sub(limit).filter(|hidden| *hidden > 0)?;
    let next = hidden.min(PAGE_SIZE);
    Some(format!("Show {next} more ({hidden} hidden)"))
}

#[component]
pub(crate) fn MatchList(found: Rc<Found>, limit: usize, on_more: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            for (place, entry) in found.matches.iter().take(limit).enumerate() {
                Card { key: "{place}", number: place + 1, entry: entry.clone() }
            }
            if let Some(label) = more(found.matches.len(), limit) {
                Button {
                    variant: ButtonVariant::Secondary,
                    on_click: move |()| on_more.call(()),
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn Card(number: usize, entry: Match) -> Element {
    rsx! {
        div { class: "text-sm rounded-lg border border-gray-800 bg-gray-900/50 px-3 py-2",
            p { class: "text-gray-300",
                span { class: "font-medium text-gray-200", "Match {number}:" }
                " "
                span { class: "font-mono text-primary", "\"{entry.full_match}\"" }
                " at index {entry.index}"
            }
            if !entry.groups.is_empty() {
                div { class: "mt-1 flex flex-col gap-0.5 pl-4 text-gray-400",
                    for (place, group) in entry.groups.iter().enumerate() {
                        p { key: "{place}",
                            "Group {place + 1}: "
                            Taken { value: group.clone() }
                        }
                    }
                }
            }
            if let Some(named) = &entry.named_groups {
                div { class: "mt-1 flex flex-col gap-0.5 pl-4 text-gray-400",
                    for (place, (name, value)) in named.iter().enumerate() {
                        p { key: "{place}",
                            "{name}: "
                            Taken { value: value.clone() }
                        }
                    }
                }
            }
        }
    }
}

/// What a group took: its text, or `undefined` for one that took no part, as
/// for a numbered group and, since #885, a named one.
#[component]
fn Taken(value: Option<String>) -> Element {
    rsx! {
        if let Some(value) = value {
            span { class: "font-mono", "{value}" }
        } else {
            span { class: "text-gray-600 italic", "undefined" }
        }
    }
}
