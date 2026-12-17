//! The option a person sets, and how it is drawn: `main`'s `{ keySize }` and
//! the options pane of `RsaKeyGenerator.tsx`.

use dioxus::prelude::*;
use logic_rsa::KEY_SIZES;
use serde::{Deserialize, Serialize};
use ui::components::toggle_button::ToggleButton;
use ui::shells::generator::Edit;

/// What is saved under the Tool's key. The size is a number, as `main` saves it,
/// so one that is not offered (a saved `1024`) is kept and refused when the Tool
/// runs, and text in its place is not an option and takes the default. The keys
/// are never part of it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Options {
    pub(crate) key_size: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self { key_size: 2048.0 }
    }
}

/// The note above the options, and the key size buttons, with what each size
/// costs.
pub(crate) fn draw(options: &Options, set: Callback<Edit<Options>>) -> Element {
    rsx! {
        div {
            class: "flex items-center gap-3 rounded border border-teal-800 bg-teal-950/50 px-4 py-3",
            role: "note",
            span { class: "text-lg", "aria-hidden": "true", "🔒" }
            p { class: "text-body-xs text-teal-300",
                "Keys are generated entirely in your browser. No data is sent to any server."
            }
        }
        fieldset { class: "flex flex-col gap-2",
            span { class: "text-body-xs font-medium text-gray-400", "Key size" }
            div {
                class: "flex gap-2",
                role: "group",
                "aria-label": "RSA key size",
                for bits in KEY_SIZES {
                    ToggleButton {
                        key: "{bits}",
                        pressed: options.key_size.to_bits() == f64::from(bits).to_bits(),
                        on_click: move |()| {
                            set.call(
                                Box::new(move |options: &mut Options| options.key_size = f64::from(bits)),
                            );
                        },
                        "{bits} bits"
                    }
                }
            }
            p { class: "text-body-xs text-gray-500", "2048: ~50–150 ms · 4096: ~0.4–1 s" }
        }
    }
}
