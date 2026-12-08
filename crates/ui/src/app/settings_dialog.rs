//! The Settings dialog, `main`'s `SettingsDialog.tsx`.

use dioxus::prelude::*;

use super::settings::use_settings;
use crate::primitives::dialog::{Dialog, DialogSize};
use crate::primitives::switch::Switch;

#[component]
pub(super) fn SettingsDialog(open: bool, on_close: EventHandler<()>) -> Element {
    let settings = use_settings();
    rsx! {
        Dialog {
            open,
            title: "Settings",
            size: DialogSize::Small,
            on_close_request: on_close,
            div { class: "flex flex-col gap-4",
                div { class: "flex items-center justify-between gap-3",
                    label {
                        class: "flex cursor-pointer flex-col gap-0.5",
                        r#for: "bg-animation",
                        span { class: "text-body-sm text-gray-200", "Background animation" }
                        span { class: "text-body-xs text-gray-500",
                            "Twinkle stars effect (may increase CPU usage)"
                        }
                    }
                    Switch {
                        checked: settings.may_animate(),
                        id: "bg-animation",
                        on_change: move |on| settings.set_animation(on),
                    }
                }
            }
        }
    }
}
