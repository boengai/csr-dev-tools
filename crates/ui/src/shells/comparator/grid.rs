//! The diff the comparator shell draws under the two texts: its label with a
//! Copy that takes the unified diff, then the rows side by side, or the empty
//! state while there is no diff. Every line is a text node: nothing a user
//! types is ever parsed as markup.

use std::rc::Rc;

use dioxus::prelude::*;

use super::diff::{Change, Diff, DiffCell, DiffSpan, Mark};
use crate::components::copy_button::CopyButton;

/// What the output says while there is no diff, `main`'s empty state.
pub(super) const EMPTY: &str = "Paste text into Original and Modified to see the differences";

/// The output region: `main`'s `data-slot="tool-output"`.
pub(super) fn output(diff: Option<&Rc<Diff>>) -> Element {
    rsx! {
        div { class: "contents", "data-slot": "tool-output",
            div { class: "flex items-center gap-1",
                span { class: "text-body-sm font-medium text-gray-400", "Diff Output" }
                // Disabled while there is no diff.
                CopyDiff { diff: diff.cloned() }
            }
            div {
                class: "overflow-auto rounded-lg border border-gray-800 bg-gray-950 font-mono text-sm",
                role: "region",
                "aria-label": "Diff output",
                "aria-live": "polite",
                match diff.filter(|diff| !diff.rows.is_empty()) {
                    Some(diff) => rsx! {
                        DiffHead {}
                        DiffRows { diff: diff.clone() }
                    },
                    None => rsx! {
                        p { class: "p-3 text-gray-600", "data-slot": "empty-state", "{EMPTY}" }
                    },
                }
            }
        }
    }
}

/// The Copy of the unified diff. The patch is copied into the button only when
/// the diff is a new one: the shell redraws on every keystroke, and a patch of
/// megabytes must not be cloned for each.
#[component]
fn CopyDiff(diff: Option<Rc<Diff>>) -> Element {
    let unified = diff.map_or_else(String::new, |diff| diff.unified.clone());
    rsx! {
        CopyButton { label: "diff", value: unified }
    }
}

/// The two column labels, which stay at the top as the rows scroll.
#[component]
fn DiffHead() -> Element {
    rsx! {
        div { class: "sticky top-0 z-10 grid grid-cols-2 border-b border-gray-800 bg-gray-950",
            div { class: "px-3 py-1.5 text-xs font-medium text-gray-500", "Original" }
            div { class: "border-l border-gray-800 px-3 py-1.5 text-xs font-medium text-gray-500",
                "Modified"
            }
        }
    }
}

/// The rows. The shell hands the same diff to every draw while the texts are
/// not changing, and this does not draw again for it: typing in an editor
/// redraws the inputs and not the grid (`main` memoizes `DiffRows` so).
#[component]
fn DiffRows(diff: Rc<Diff>) -> Element {
    rsx! {
        div { class: "grid grid-cols-2",
            for (place, row) in diff.rows.iter().enumerate() {
                div {
                    key: "{place}",
                    class: "col-span-2 grid grid-cols-subgrid",
                    Cell { cell: row.left.clone(), right: false }
                    div { class: "border-l border-gray-800",
                        Cell { cell: row.right.clone(), right: true }
                    }
                }
            }
        }
    }
}

/// The `data-state` a mark is drawn with: what the stylesheet colours by.
fn state(mark: Mark) -> &'static str {
    match mark {
        Mark::Unchanged => "unchanged",
        Mark::Added => "added",
        Mark::Removed => "removed",
        Mark::Empty => "empty",
    }
}

/// One side of a row: the line's number, a bar, and its text. A changed line
/// that has a partner marks the words that differ.
#[component]
fn Cell(cell: DiffCell, right: bool) -> Element {
    let state = state(cell.mark);
    rsx! {
        div {
            class: "flex data-[state=added]:bg-success/10 data-[state=removed]:bg-error/10",
            "data-state": state,
            span { class: "w-10 shrink-0 py-px pr-2 text-right text-gray-600 select-none",
                if let Some(number) = cell.number {
                    "{number}"
                }
            }
            span {
                class: "w-0.5 shrink-0 bg-transparent data-[state=added]:bg-success data-[state=removed]:bg-error",
                "data-state": state,
            }
            span {
                class: "min-w-0 flex-1 py-px pl-2 text-gray-400 whitespace-pre-wrap [overflow-wrap:anywhere] data-[state=added]:text-success data-[state=removed]:text-error",
                "data-state": state,
                match (cell.mark, cell.spans) {
                    (Mark::Empty, _) => rsx! {},
                    (_, Some(spans)) => rsx! {
                        for (place, span) in spans.into_iter().enumerate() {
                            Words { key: "{place}", span, right }
                        }
                    },
                    // An empty line still takes a line's height.
                    (_, None) if cell.text.is_empty() => rsx! { " " },
                    (_, None) => rsx! { "{cell.text}" },
                }
            }
        }
    }
}

/// A run of words: plain where the lines agree, and tinted where this side's
/// line differs (red on the old side, green on the new).
#[component]
fn Words(span: DiffSpan, right: bool) -> Element {
    let tint = match (span.change, right) {
        (Change::Equal, _) => "",
        (_, false) => "bg-error/25",
        (_, true) => "bg-success/25",
    };
    rsx! {
        span { class: tint, "{span.text}" }
    }
}
