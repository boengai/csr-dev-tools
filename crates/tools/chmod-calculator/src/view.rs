//! What the Tool draws, part by part, in the order `main` lays them out.

use dioxus::prelude::*;
use logic_chmod_calculator::{Bit, ChmodState, Group};
use ui::components::button::{Button, ButtonSize, ButtonVariant};
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;
use ui::primitives::checkbox::Checkbox;

use crate::form::{Form, PRESETS};

/// The whole Tool for a form, in `main`'s order. What the visitor does is told
/// to the handlers, and the owner gives back a new form.
#[component]
pub(crate) fn Screen(
    form: Form,
    on_preset: EventHandler<&'static str>,
    on_octal: EventHandler<String>,
    on_symbolic: EventHandler<String>,
    on_toggle: EventHandler<(Group, Bit)>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-6",
            Presets { active: form.octal().to_owned(), on_pick: on_preset }
            Inputs {
                octal: form.octal().to_owned(),
                symbolic: form.symbolic().to_owned(),
                on_octal,
                on_symbolic,
            }
            ToolStatus { error: form.error().map(str::to_owned) }
            Grid { state: form.state(), on_toggle }
            Readouts { description: form.description(), command: form.command() }
        }
    }
}

/// The preset the octal box shows is the primary one.
fn preset_variant(active: &str, preset: &str) -> ButtonVariant {
    if active == preset {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Default
    }
}

/// The presets, five buttons.
#[component]
fn Presets(active: String, on_pick: EventHandler<&'static str>) -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            role: "group",
            "aria-label": "Common permission presets",
            for preset in PRESETS {
                Button {
                    key: "{preset}",
                    size: ButtonSize::Small,
                    variant: preset_variant(&active, preset),
                    on_click: move |()| on_pick.call(preset),
                    "{preset}"
                }
            }
        }
    }
}

/// The octal and symbolic boxes, side by side from a tablet up.
#[component]
fn Inputs(
    octal: String,
    symbolic: String,
    on_octal: EventHandler<String>,
    on_symbolic: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 tablet:flex-row",
            div { class: "flex flex-1",
                TextField {
                    label: "Octal",
                    name: "octal-input",
                    placeholder: "755",
                    value: octal,
                    on_input: move |value| on_octal.call(value),
                }
            }
            div { class: "flex flex-1 [&_input]:font-mono",
                TextField {
                    label: "Symbolic",
                    name: "symbolic-input",
                    placeholder: "rwxr-xr-x",
                    value: symbolic,
                    on_input: move |value| on_symbolic.call(value),
                }
            }
        }
    }
}

/// The column heads of the grid, one per [`Bit`].
const COLUMNS: [(Bit, &str); 3] = [
    (Bit::Read, "Read"),
    (Bit::Write, "Write"),
    (Bit::Execute, "Execute"),
];

/// A checkbox for each permission of each group, named "owner read permission"
/// and so on.
#[component]
fn Grid(state: ChmodState, on_toggle: EventHandler<(Group, Bit)>) -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table {
                class: "w-full text-body-sm",
                "aria-label": "Permission checkboxes",
                thead {
                    tr { class: "text-gray-400",
                        th {
                            class: "py-2 pr-4 text-left font-medium",
                            scope: "col",
                            span { class: "sr-only", "Group" }
                        }
                        for (_, label) in COLUMNS {
                            th {
                                key: "{label}",
                                class: "px-4 py-2 text-center font-medium",
                                scope: "col",
                                "{label}"
                            }
                        }
                    }
                }
                tbody {
                    for group in Group::ALL {
                        tr { key: "{group.name()}",
                            th {
                                class: "py-2 pr-4 text-left font-medium text-gray-300 capitalize",
                                scope: "row",
                                "{group.name()}"
                            }
                            for (bit, _) in COLUMNS {
                                td {
                                    key: "{bit.name()}",
                                    class: "px-4 py-3 text-center",
                                    Checkbox {
                                        aria_label: format!("{} {} permission", group.name(), bit.name()),
                                        checked: state.allows(group, bit),
                                        on_change: move |_| on_toggle.call((group, bit)),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The description of the mode, and the `chmod` command with its Copy button.
#[component]
fn Readouts(description: String, command: String) -> Element {
    rsx! {
        div {
            class: "rounded border border-gray-800 bg-gray-950 px-4 py-3",
            "aria-live": "polite",
            p { class: "text-body-xs text-gray-400", "Permission Description" }
            p { class: "mt-1 text-body-sm text-gray-200", "{description}" }
        }
        div {
            class: "flex items-center justify-between gap-2 rounded border border-gray-800 bg-gray-950 px-4 py-3",
            "aria-live": "polite",
            code { class: "font-mono text-body-sm text-gray-200", "{command}" }
            CopyButton { label: "chmod command", value: command }
        }
    }
}

#[cfg(test)]
mod tests;
