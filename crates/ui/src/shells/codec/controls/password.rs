//! A password in the controls row, `main`'s `FieldForm` with `type="password"`
//! and a Show/Hide `suffix` in `sourceToolbarSlot`, as AES Encrypt/Decrypt
//! draws it. Its value reaches the conversion as text, and is never saved: the
//! shell writes only the open mode and a mode's `source_key`. It is dropped
//! when the Tool resets (`main`'s `onClearInput`), and a change runs the Tool
//! once the user pauses (`main`'s `recomputeSoon`), since a key derived from a
//! password is slow to make.

use dioxus::prelude::*;

use super::super::mode::{AsyncMode, CodecProps, ConvertAsync};
use super::super::run::Behaviour;
use super::Control;
use crate::components::text_field::{FieldType, TextField};

/// A password in the controls row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CodecPassword {
    /// Names the field ("Password"): its label.
    pub label: &'static str,
    /// The input's `name`, which the specs find it by ("dialog-password").
    pub name: &'static str,
    pub placeholder: &'static str,
    /// The key of the one mode the field shows in. `None` shows it in every
    /// mode. The value is held in a mode that does not show it.
    pub only_in: Option<&'static str>,
}

/// What a Codec Tool with a password hands its shell: [`CodecProps`], with the
/// password, and a conversion that takes it as text and waits for the browser.
#[derive(Clone, Copy, PartialEq)]
pub struct CodecPasswordProps {
    pub description: Option<&'static str>,
    pub mode_key: registry::StorageKey,
    pub modes: &'static [AsyncMode],
    pub password: &'static CodecPassword,
}

impl CodecPasswordProps {
    pub(in crate::shells::codec) fn tool(self) -> CodecProps<ConvertAsync> {
        CodecProps {
            description: self.description,
            mode_key: self.mode_key,
            modes: self.modes,
        }
    }
}

impl Control for CodecPassword {
    /// No password until one is typed.
    fn initial(&self) -> &'static str {
        ""
    }

    fn only_in(&self) -> Option<&'static str> {
        self.only_in
    }

    fn draw(&self, chosen: &str, on_choose: Callback<String>) -> Element {
        rsx! {
            PasswordField {
                label: self.label,
                name: self.name,
                placeholder: self.placeholder,
                value: chosen.to_owned(),
                on_input: on_choose,
            }
        }
    }

    fn behaviour(&self) -> Behaviour {
        Behaviour {
            after_pause: true,
            clears_on_reset: true,
        }
    }
}

/// The field, with the button that shows or hides what is typed.
#[component]
fn PasswordField(
    label: &'static str,
    name: &'static str,
    placeholder: &'static str,
    value: String,
    on_input: Callback<String>,
) -> Element {
    let mut shown = use_signal(|| false);
    let (action, text) = if shown() {
        ("Hide password", "Hide")
    } else {
        ("Show password", "Show")
    };
    rsx! {
        div { class: "w-full tablet:max-w-sm",
            TextField {
                label,
                name,
                placeholder,
                value,
                field_type: if shown() { FieldType::Text } else { FieldType::Password },
                on_input: move |text| on_input.call(text),
                suffix: rsx! {
                    button {
                        aria_label: action,
                        class: "cursor-pointer text-body-xs text-gray-400 transition-colors hover:text-primary",
                        r#type: "button",
                        onclick: move |_| shown.toggle(),
                        "{text}"
                    }
                },
            }
        }
    }
}
