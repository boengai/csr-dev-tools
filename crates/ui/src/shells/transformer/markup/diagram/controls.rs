//! The examples row above the status slot, and the button that repairs a
//! refused source inside it.

use dioxus::prelude::*;

use super::{Diagrammed, Repair};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::shells::transformer::Preset;
use crate::shells::transformer::controls::Controls;
use crate::shells::transformer::run::Transform;

pub(super) struct ExamplesRow {
    pub(super) examples: &'static [Preset],
    pub(super) result_label: &'static str,
}

impl Controls for ExamplesRow {
    fn initial(&self) -> String {
        String::new()
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                div { class: "flex flex-wrap items-center gap-2",
                    span { class: "text-body-xs text-gray-500", "Examples" }
                    for example in self.examples.iter().copied() {
                        Button {
                            key: "{example.label}",
                            size: ButtonSize::Small,
                            variant: ButtonVariant::Secondary,
                            aria_label: format!("Use {} example", example.label),
                            on_click: move |()| set(transform, example.source.to_owned()),
                            "{example.label}"
                        }
                    }
                }
            }
        }
    }
}

/// The source becomes `source`, which runs the Tool and is saved at once.
pub(super) fn set(mut transform: Transform, source: String) {
    transform.replace(source);
}

/// The button for what repairs `error`, and nothing when the Tool knows no
/// repair. It is asked of the source as it is typed now, as `main` asks it, so
/// a press never puts back an older source.
pub(super) fn repair_button<D: Diagrammed>(transform: Transform, error: &str) -> Element {
    let Some(Repair { label, source }) = D::repair(&transform.source(), error) else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex",
            Button {
                size: ButtonSize::Small,
                variant: ButtonVariant::Warning,
                on_click: move |()| set(transform, source.clone()),
                "{label}"
            }
        }
    }
}
