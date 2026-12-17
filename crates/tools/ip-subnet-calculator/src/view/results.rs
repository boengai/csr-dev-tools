//! The results of a subnet: eight values to copy, and the two binary rows.

use dioxus::prelude::*;
use logic_ip_subnet::{SubnetResult, bits_note, group_digits, split_binary};
use ui::components::copy_button::CopyButton;

/// What a result row says about the host count of a /32 and a /31.
const SINGLE_HOST: &str = "Single Host";
const POINT_TO_POINT: &str = "Point-to-Point Link (RFC 3021)";

/// The label next to the host count: a /32 is one host, a /31 is a link.
pub(super) fn badge(prefix_length: u8) -> Option<&'static str> {
    match prefix_length {
        32 => Some(SINGLE_HOST),
        31 => Some(POINT_TO_POINT),
        _ => None,
    }
}

/// The rows of the grid, in `main`'s order: the label and the text.
pub(super) fn rows(result: &SubnetResult) -> [(&'static str, String); 8] {
    [
        ("Network Address", result.network_address.clone()),
        ("Broadcast Address", result.broadcast_address.clone()),
        ("Subnet Mask", result.subnet_mask.clone()),
        ("Wildcard Mask", result.wildcard_mask.clone()),
        ("First Usable Host", result.first_usable_host.clone()),
        ("Last Usable Host", result.last_usable_host.clone()),
        ("Total Hosts", group_digits(result.total_hosts)),
        ("CIDR Notation", result.cidr.clone()),
    ]
}

/// The subnet: the grid of values, and below it the binary rows, announced
/// when they change.
#[component]
pub(super) fn Results(result: SubnetResult) -> Element {
    let badge = badge(result.prefix_length);
    rsx! {
        div {
            class: "flex w-full flex-col gap-4 tablet:w-[65%]",
            "aria-live": "polite",
            div { class: "grid grid-cols-1 gap-2 tablet:grid-cols-2",
                for (label, value) in rows(&result) {
                    Row {
                        key: "{label}",
                        label,
                        badge: badge.filter(|_| label == "Total Hosts"),
                        value,
                    }
                }
            }
            Binary { result }
        }
    }
}

/// One value with its label, and a button to copy it.
#[component]
fn Row(label: &'static str, value: String, badge: Option<&'static str>) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-2 rounded-md border border-gray-800 bg-gray-950 px-3 py-2",
            div { class: "min-w-0",
                p { class: "text-body-xs text-gray-500", "{label}" }
                p { class: "truncate font-mono text-body-sm text-gray-200",
                    "{value}"
                    if let Some(badge) = badge {
                        span { class: "ml-2 rounded bg-sky-900/50 px-1.5 py-0.5 font-sans text-body-xs text-sky-400",
                            "{badge}"
                        }
                    }
                }
            }
            CopyButton { label, value }
        }
    }
}

/// The address and the mask in binary, and the key to the two colours.
#[component]
fn Binary(result: SubnetResult) -> Element {
    let prefix = result.prefix_length;
    rsx! {
        div { class: "flex flex-col gap-3 rounded-md border border-gray-800 bg-gray-950 p-3",
            p { class: "text-body-xs font-medium text-gray-400", "Binary Representation" }
            div { class: "flex flex-col gap-2",
                div {
                    p { class: "mb-1 text-body-xs text-gray-500", "IP Address (binary)" }
                    BinaryRow { binary: result.binary_ip, prefix }
                }
                div {
                    p { class: "mb-1 text-body-xs text-gray-500", "Subnet Mask (binary)" }
                    BinaryRow { binary: result.binary_mask, prefix }
                }
            }
            div { class: "flex gap-4 text-body-xs",
                Key { swatch: "bg-sky-400", name: "Network bits" }
                Key { swatch: "bg-amber-400", name: "Host bits" }
            }
        }
    }
}

/// An address in binary, its network bits blue and its host bits yellow, and a
/// note for a screen reader, which cannot see the colours.
#[component]
fn BinaryRow(binary: String, prefix: u8) -> Element {
    let (network, host) = split_binary(&binary, prefix);
    rsx! {
        span { class: "font-mono text-body-sm",
            if !network.is_empty() {
                span { class: "text-sky-400", "{network}" }
            }
            if !host.is_empty() {
                span { class: "text-amber-400", "{host}" }
            }
            span { class: "sr-only", "{bits_note(prefix)}" }
        }
    }
}

/// A swatch and the name of what it colours.
#[component]
fn Key(swatch: &'static str, name: &'static str) -> Element {
    rsx! {
        span { class: "flex items-center gap-1",
            span { class: "{swatch} inline-block h-2.5 w-2.5 rounded-sm" }
            span { class: "text-gray-500", "{name}" }
        }
    }
}
