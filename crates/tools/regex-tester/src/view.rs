//! What the dialog draws, in the order `main` lays it out: the presets, the
//! pattern with its flags, the test text, the status, a divider, and the
//! output: its heading, the highlighted text and the match list.

use std::rc::Rc;

use dioxus::prelude::*;
use ui::components::code_field::CodeField;
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::components::toggle_button::{ToggleButton, ToggleSize};
use ui::components::tool_status::ToolStatus;

use crate::matches::MatchList;
use crate::session::{Edit, Flag, Flags, Found};

/// Common patterns, `main`'s `PRESETS`. A press sets the pattern alone, and
/// keeps the flags.
pub(crate) const PRESETS: [(&str, &str); 5] = [
    ("Email", r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}"),
    ("URL", r"https?://[^\s]+"),
    ("IPv4", r"\b(?:\d{1,3}\.){3}\d{1,3}\b"),
    (
        "UUID",
        r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
    ),
    ("Hex color", r"#(?:[0-9a-fA-F]{3}){1,2}\b"),
];

/// The whole dialog for a state. What the visitor does is told to the
/// handlers, and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    pattern: String,
    flags: Flags,
    text: String,
    error: Option<String>,
    pending: bool,
    found: Option<Rc<Found>>,
    limit: usize,
    on_edit: EventHandler<Edit>,
    on_more: EventHandler<()>,
    on_fault: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Presets { on_edit }
            div { class: "flex flex-col gap-4",
                TextField {
                    label: "Pattern",
                    name: "pattern",
                    placeholder: r"\d+",
                    value: pattern,
                    on_input: move |pattern| on_edit.call(Edit::Pattern(pattern)),
                    label_extra: rsx! {
                        FlagToggles { flags, on_edit }
                    },
                }
                CodeField {
                    label: "Test String",
                    name: "test-string",
                    placeholder: "Enter text to test against...",
                    value: text,
                    on_input: move |text| on_edit.call(Edit::Text(text)),
                    on_fault,
                }
            }
            ToolStatus { error }
            div { class: "border-t-2 border-dashed border-gray-900" }
            div {
                "aria-live": "polite",
                class: "flex min-h-0 min-w-0 flex-1 flex-col gap-2",
                Heading { pending, found: found.clone() }
                Highlighted { found: found.clone() }
                if let Some(found) = found.filter(|found| !found.matches.is_empty()) {
                    MatchList { found, limit, on_more }
                }
            }
        }
    }
}

#[component]
fn Presets(on_edit: EventHandler<Edit>) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 text-body-xs text-gray-400",
            span { "Presets:" }
            for (label, pattern) in PRESETS {
                button {
                    key: "{label}",
                    class: "cursor-pointer rounded border border-gray-700 px-2 py-0.5 transition-colors hover:border-primary hover:text-primary",
                    r#type: "button",
                    onclick: move |_| on_edit.call(Edit::Pattern(pattern.to_owned())),
                    "{label}"
                }
            }
        }
    }
}

/// The three flags, in the pattern's label.
#[component]
fn FlagToggles(flags: Flags, on_edit: EventHandler<Edit>) -> Element {
    rsx! {
        span { class: "ml-2 flex gap-1",
            for flag in Flag::ALL {
                ToggleButton {
                    key: "{flag.letter()}",
                    aria_label: "Toggle {flag.letter()} flag",
                    pressed: flags.has(flag),
                    size: ToggleSize::Compact,
                    on_click: move |()| on_edit.call(Edit::Flag(flag)),
                    "{flag.letter()}"
                }
            }
        }
    }
}

/// How many matches there are, or what is being waited for.
pub(crate) fn heading(pending: bool, count: Option<usize>) -> String {
    match count {
        _ if pending => "Computing...".to_owned(),
        Some(1) => "1 match found".to_owned(),
        Some(count) => format!("{count} matches found"),
        None => "Output".to_owned(),
    }
}

#[component]
fn Heading(pending: bool, found: Option<Rc<Found>>) -> Element {
    let count = found.as_ref().map(|found| found.matches.len());
    rsx! {
        div { class: "flex items-center gap-2",
            span { class: "text-body-sm font-medium text-gray-400", "{heading(pending, count)}" }
            if let Some(found) = found {
                if found.capped {
                    span { class: "text-body-xs text-warning", "Showing first 5,000 matches" }
                }
                if !found.copy.is_empty() {
                    CopyButton { label: "matches", value: found.copy.clone() }
                }
            }
        }
    }
}

/// The test text with its matches marked.
#[component]
fn Highlighted(found: Option<Rc<Found>>) -> Element {
    rsx! {
        div { class: "text-sm overflow-auto rounded-lg border border-gray-800 bg-gray-950 p-3 font-mono whitespace-pre-wrap wrap-break-word",
            if let Some(found) = found {
                // By place: the segments are replaced as a whole.
                for (place, segment) in found.segments.iter().enumerate() {
                    span {
                        key: "{place}",
                        class: if segment.is_match { "rounded-xs bg-primary/20 text-primary" } else { "text-gray-400" },
                        "{segment.text}"
                    }
                }
            } else {
                p { class: "text-gray-600", "Highlighted matches will appear here..." }
            }
        }
    }
}
