//! The Settings dialog, `main`'s `SettingsDialog.tsx`, with a link to the font
//! licence notice that `main` does not have (#1007).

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
                a {
                    class: "self-start rounded-sm text-body-xs text-gray-400 underline hover:text-gray-200 focus-visible:ring-2 focus-visible:ring-primary",
                    href: "/licenses/fonts/NOTICE.txt",
                    rel: "noopener noreferrer",
                    target: "_blank",
                    // Without it WebKit leaves a link out of the Tab order, and Tab
                    // from the switch would leave the dialog.
                    tabindex: "0",
                    "Licences"
                }
            }
        }
    }
}
