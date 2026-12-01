//! What the Tool draws, part by part, in the order `main` lays them out.

use dioxus::prelude::*;
use logic_aspect_ratio::Dimension;
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;

use crate::form::{Form, PRESETS};

/// The whole Tool for a form, in `main`'s order. What the visitor does is told
/// to the handlers, and the owner gives back a new form.
#[component]
pub(crate) fn Screen(
    form: Form,
    on_width: EventHandler<String>,
    on_height: EventHandler<String>,
    on_ratio: EventHandler<String>,
    on_preset: EventHandler<&'static str>,
    on_lock: EventHandler<Dimension>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col items-center justify-center gap-4",
            ToolStatus { error: form.error().map(str::to_owned) }
            div {
                class: "flex w-full flex-col gap-4",
                "aria-live": "polite",
                div { class: "flex w-full items-center gap-2 *:min-w-0 *:flex-1",
                    TextField {
                        label: "Width",
                        name: "width",
                        placeholder: "1920",
                        value: form.width().to_owned(),
                        on_input: move |value| on_width.call(value),
                        label_extra: rsx! {
                            LockToggle {
                                side: Dimension::Width,
                                locked: form.locked() == Some(Dimension::Width),
                                on_press: on_lock,
                            }
                        },
                        suffix: rsx! {
                            CopyButton { label: "Width", value: form.width().to_owned() }
                        },
                    }
                    TextField {
                        label: "Height",
                        name: "height",
                        placeholder: "1080",
                        value: form.height().to_owned(),
                        on_input: move |value| on_height.call(value),
                        label_extra: rsx! {
                            LockToggle {
                                side: Dimension::Height,
                                locked: form.locked() == Some(Dimension::Height),
                                on_press: on_lock,
                            }
                        },
                        suffix: rsx! {
                            CopyButton { label: "Height", value: form.height().to_owned() }
                        },
                    }
                }
                TextField {
                    label: "Ratio",
                    name: "ratio",
                    placeholder: "16:9",
                    value: form.ratio().to_owned(),
                    on_input: move |value| on_ratio.call(value),
                    suffix: rsx! {
                        CopyButton { label: "Ratio", value: form.ratio().to_owned() }
                    },
                }
                Presets { ratio: form.ratio().to_owned(), on_pick: on_preset }
            }
        }
    }
}

/// The class a preset button has: outlined and tinted blue when the ratio box
/// holds its label exactly, else grey.
fn preset_class(ratio: &str, label: &str) -> &'static str {
    if ratio == label {
        "rounded-md border border-blue-500 bg-blue-500/20 px-3 py-1.5 text-body-sm text-blue-300 transition-colors"
    } else {
        "rounded-md border border-gray-600 px-3 py-1.5 text-body-sm text-gray-300 transition-colors hover:border-gray-400"
    }
}

/// The presets, five buttons. `main` draws them raw: `Button` has no state
/// that marks one as the ratio shown.
#[component]
fn Presets(ratio: String, on_pick: EventHandler<&'static str>) -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (label , _ , _) in PRESETS {
                button {
                    key: "{label}",
                    class: preset_class(&ratio, label),
                    r#type: "button",
                    onclick: move |_| on_pick.call(label),
                    "{label}"
                }
            }
        }
    }
}

/// What a lock toggle says: its title, which the specs find it by.
fn lock_title(side: Dimension, locked: bool) -> &'static str {
    match (side, locked) {
        (Dimension::Width, false) => "Lock width",
        (Dimension::Width, true) => "Unlock width",
        (Dimension::Height, false) => "Lock height",
        (Dimension::Height, true) => "Unlock height",
    }
}

/// The padlock a lock toggle shows: closed when it is locked.
fn lock_icon(locked: bool) -> &'static str {
    if locked { "🔒" } else { "🔓" }
}

/// The padlock beside a dimension's label. Its hit area reaches 10px past it
/// (`before:inset-[-10px]`), as on `main`.
#[component]
fn LockToggle(side: Dimension, locked: bool, on_press: EventHandler<Dimension>) -> Element {
    rsx! {
        button {
            class: if locked { "relative ml-2 text-body-xs text-blue-400 before:absolute before:inset-[-10px] before:content-['']" } else { "relative ml-2 text-body-xs text-gray-500 before:absolute before:inset-[-10px] before:content-['']" },
            r#type: "button",
            title: lock_title(side, locked),
            onclick: move |_| on_press.call(side),
            "{lock_icon(locked)}"
        }
    }
}

#[cfg(test)]
mod tests;
