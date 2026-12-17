//! What the two tabs draw alike: a password box that can be shown, the run
//! button with its Cancel, and the line that counts the seconds.

use dioxus::prelude::*;
use ui::components::button::{Button, ButtonVariant};
use ui::components::text_field::{FieldType, TextField};

use crate::worker;

/// The password box, masked until the visitor shows it. `main`'s `TextInput`
/// takes `disabled` and `onEnter`, which `TextField` does not: the field sits
/// in a `fieldset`, which disables the input and the Show button while a run
/// is going, and hears Enter as it comes up from the input.
#[component]
pub(crate) fn PasswordField(
    aria_label: &'static str,
    name: &'static str,
    placeholder: &'static str,
    value: String,
    disabled: bool,
    on_input: EventHandler<String>,
    on_enter: EventHandler<()>,
) -> Element {
    let mut visible = use_signal(|| false);
    // A password shown when a run starts is masked until it ends: the Show
    // button is disabled with the box, and could not hide it.
    let shown = visible() && !disabled;
    rsx! {
        fieldset {
            disabled,
            class: if disabled { "opacity-50" },
            onkeydown: move |event| {
                if event.key() == Key::Enter {
                    on_enter.call(());
                }
            },
            TextField {
                label: "",
                aria_label,
                name,
                placeholder,
                value,
                on_input,
                field_type: if shown { FieldType::Text } else { FieldType::Password },
                suffix: rsx! {
                    button {
                        class: "cursor-pointer text-body-xs text-gray-400 transition-colors hover:text-primary",
                        r#type: "button",
                        "aria-label": if shown { "Hide password" } else { "Show password" },
                        // Enter on this button is a press of it, not of the box.
                        onkeydown: move |event| event.stop_propagation(),
                        onclick: move |_| visible.set(!shown),
                        if shown {
                            "Hide"
                        } else {
                            "Show"
                        }
                    }
                },
            }
        }
    }
}

/// The run button, as wide as the room, and Cancel beside it while it runs.
#[component]
pub(crate) fn RunRow(
    label: &'static str,
    busy_label: &'static str,
    running: bool,
    on_run: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex gap-2",
            div { class: "grow",
                Button {
                    block: true,
                    disabled: running,
                    variant: ButtonVariant::Primary,
                    on_click: move |()| on_run.call(()),
                    if running {
                        "{busy_label}"
                    } else {
                        "{label}"
                    }
                }
            }
            if running {
                Button {
                    variant: ButtonVariant::Secondary,
                    on_click: move |()| worker::cancel(),
                    "Cancel"
                }
            }
        }
    }
}

/// `main`'s `toFixed`: the digits asked for, and of two that are as near, the
/// larger. Rust's `format!` takes the even one, which is not the same for a
/// value that is exact in binary, such as 0.125 s. A value that only comes
/// near a tie in binary is left to `round`.
fn fixed(value: f64, scale: f64, digits: usize) -> String {
    let scaled = value * scale;
    let rounded = if (scaled.fract() - 0.5).abs() < f64::EPSILON {
        scaled.floor() + 1.0
    } else {
        scaled.round()
    };
    format!("{:.digits$}", rounded / scale)
}

/// `value.toFixed(1)`.
pub(crate) fn tenths(value: f64) -> String {
    fixed(value, 10.0, 1)
}

/// `value.toFixed(2)`.
pub(crate) fn hundredths(value: f64) -> String {
    fixed(value, 100.0, 2)
}

/// "Hashing... 1.2s" while a run goes.
#[component]
pub(crate) fn Running(busy_label: &'static str, seconds: f64) -> Element {
    let shown = tenths(seconds);
    rsx! {
        p { class: "text-body-xs text-gray-400", role: "status", "{busy_label} {shown}s" }
    }
}
