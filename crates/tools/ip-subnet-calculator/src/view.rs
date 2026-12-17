//! What the Tool draws, part by part, in the order `main` lays them out: the
//! two tabs of boxes, the status, the preset prefixes, and, once the boxes
//! make a subnet, its results beside them. Whatever a visitor typed is a text
//! node or an attribute value, so it is never read as markup.

use dioxus::prelude::*;
use logic_ip_subnet::{Input, Mode};
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;
use ui::primitives::tabs::{TabItem, Tabs};

use crate::form::{Edit, PRESETS};

mod results;

use results::Results;

/// The whole Tool for a set of boxes, in `main`'s order. What the visitor
/// does is told to the handler, and the owner gives back new boxes.
#[component]
pub(crate) fn Screen(input: Input, on_edit: EventHandler<Edit>) -> Element {
    let computation = input.compute();
    let result = computation.result().cloned();
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex flex-col gap-4 tablet:flex-row tablet:items-start",
                div { class: "flex w-full flex-col gap-4 tablet:w-[35%]",
                    Boxes { input, on_edit }
                    ToolStatus { error: computation.error().map(|error| error.message().to_owned()) }
                    Presets {
                        active: result.as_ref().map(|result| result.prefix_length),
                        on_pick: move |prefix| on_edit.call(Edit::Preset(prefix)),
                    }
                }
                if let Some(result) = result {
                    Results { result }
                }
            }
        }
    }
}

/// The two tabs, "CIDR Notation" with its one box and "IP + Mask" with its
/// two. The Tool holds which is showing (`value`), so the tabs only report.
#[component]
fn Boxes(input: Input, on_edit: EventHandler<Edit>) -> Element {
    let items = vec![
        TabItem::new(
            Mode::Cidr.value(),
            "CIDR Notation",
            rsx! {
                TextField {
                    label: "CIDR Notation",
                    name: "cidr-input",
                    placeholder: "192.168.1.0/24",
                    value: input.cidr.clone(),
                    on_input: move |value| on_edit.call(Edit::Cidr(value)),
                }
            },
        ),
        TabItem::new(
            Mode::IpMask.value(),
            "IP + Mask",
            rsx! {
                div { class: "flex flex-col gap-3",
                    TextField {
                        label: "IP Address",
                        name: "ip-input",
                        placeholder: "192.168.1.0",
                        value: input.ip.clone(),
                        on_input: move |value| on_edit.call(Edit::Ip(value)),
                    }
                    TextField {
                        label: "Subnet Mask",
                        name: "mask-input",
                        placeholder: "255.255.255.0",
                        value: input.mask.clone(),
                        on_input: move |value| on_edit.call(Edit::Mask(value)),
                    }
                }
            },
        ),
    ];
    rsx! {
        Tabs {
            items,
            value: Some(input.mode.value().to_owned()),
            on_change: move |value: String| {
                if let Some(mode) = Mode::from_value(&value) {
                    on_edit.call(Edit::Mode(mode));
                }
            },
        }
    }
}

/// What every preset has: `main`'s classes, with its two states on
/// `data-state`.
const PRESET: &str = "rounded-md px-2.5 py-1 text-body-xs font-medium transition-colors data-[state=active]:bg-gray-700 data-[state=active]:text-gray-100 data-[state=inactive]:bg-gray-900 data-[state=inactive]:text-gray-400 data-[state=inactive]:hover:bg-gray-800 data-[state=inactive]:hover:text-gray-300";

/// The common prefixes, a button each. The one the result has is marked.
/// `main` draws them raw, since `Button` has no active state, and so do we:
/// `ToggleButton`'s idle grey text fails the contrast check that axe holds
/// this page to (the a11y baseline).
#[component]
fn Presets(active: Option<u8>, on_pick: EventHandler<u8>) -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-1.5",
            role: "group",
            "aria-label": "Common prefix lengths",
            for prefix in PRESETS {
                button {
                    key: "{prefix}",
                    class: PRESET,
                    r#type: "button",
                    "aria-label": "Set prefix length to {prefix}",
                    "data-state": if active == Some(prefix) { "active" } else { "inactive" },
                    onclick: move |_| on_pick.call(prefix),
                    "/{prefix}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
