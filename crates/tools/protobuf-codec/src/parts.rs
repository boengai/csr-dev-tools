//! The pieces of the dialog: the message type's select, the format's radio
//! group, the result's row, and the result.

use dioxus::prelude::*;
use ui::components::copy_button::CopyButton;
use ui::primitives::radio::{RadioGroup, RadioOption};
use ui::primitives::select::{Select, SelectOption, SelectSize};

use crate::codec::{Action, FORMATS};

/// The message types the schema defines. A decode's select is the compact one,
/// beside the format's radios.
#[component]
pub(crate) fn MessageType(
    action: Action,
    names: Vec<String>,
    value: String,
    on_type: EventHandler<String>,
) -> Element {
    let options: Vec<SelectOption> = names
        .into_iter()
        .map(|name| SelectOption::new(name.clone(), name))
        .collect();
    rsx! {
        Select {
            aria_label: "Message type",
            placeholder: "Select message type",
            options,
            value: Some(value),
            size: if action == Action::Decode { SelectSize::Compact } else { SelectSize::Default },
            on_change: on_type,
        }
    }
}

/// Base64, Hex or Binary, under `label`, which names the group. With no label
/// there is none drawn, and the group has no name, as `main`'s `FieldForm`.
#[component]
pub(crate) fn Format(
    label: &'static str,
    value: String,
    on_format: EventHandler<String>,
) -> Element {
    let options = FORMATS
        .iter()
        .map(|(value, label)| RadioOption::new(*value, *label))
        .collect();
    rsx! {
        fieldset { class: "flex w-full flex-col gap-1",
            if !label.is_empty() {
                label {
                    class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                    r#for: "protobuf-format",
                    id: "protobuf-format-label",
                    "{label}"
                }
            }
            RadioGroup {
                id: "protobuf-format",
                aria_labelledby: (!label.is_empty()).then(|| "protobuf-format-label".to_owned()),
                options,
                value,
                on_change: on_format,
            }
        }
    }
}

/// "Result", Copy for it and Download for it. Both act only on a result that
/// was made for the inputs on screen (`current`); Copy has nothing to take from
/// one of zero bytes.
#[component]
pub(crate) fn ResultRow(
    padded: bool,
    action: Action,
    result: Option<String>,
    current: bool,
    on_download: EventHandler<()>,
) -> Element {
    let disabled = !(current && result.is_some());
    let value = if current {
        result.unwrap_or_default()
    } else {
        String::new()
    };
    rsx! {
        div { class: if padded { "flex items-center gap-1 pl-2" } else { "flex items-center gap-1" },
            span { "Result" }
            CopyButton { label: "result", value }
            button {
                class: "inline-flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-md p-1.5 text-body-sm transition-colors hover:bg-gray-800 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50",
                r#type: "button",
                "aria-label": action.download_label(),
                disabled,
                onclick: move |_| on_download.call(()),
                DownloadGlyph {}
            }
        }
    }
}

/// `main`'s `DownloadIcon`, at 16 px.
#[component]
fn DownloadGlyph() -> Element {
    rsx! {
        svg {
            fill: "none",
            height: "16",
            stroke: "currentColor",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            stroke_width: "2",
            view_box: "0 0 24 24",
            width: "16",
            xmlns: "http://www.w3.org/2000/svg",
            path { d: "M12 15V3" }
            path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
            path { d: "m7 10 5 5 5-5" }
        }
    }
}

/// The result, or what to do to get one. A result of zero bytes says so.
#[component]
pub(crate) fn Output(action: Action, result: Option<String>) -> Element {
    let (placeholder, text) = match result {
        None => (Some(action.result_placeholder()), String::new()),
        Some(text) if text.is_empty() => (Some("Empty message: 0 bytes"), text),
        Some(text) => (None, text),
    };
    rsx! {
        fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
            pre {
                class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                "data-has-value": placeholder.is_none().then_some(""),
                if let Some(placeholder) = placeholder {
                    span { class: "text-gray-600", "{placeholder}" }
                } else {
                    "{text}"
                }
            }
        }
    }
}
