//! What the Tool draws, `main`'s `BackgroundRemover`: the background choice, the
//! original, and the cut-out or that it is being made.

use dioxus::prelude::*;
use logic_background_remover::Background;
use ui::components::color_input::ColorInput;
use ui::components::noto_emoji::{Emoji, NotoEmoji};
use ui::primitives::radio::{RadioGroup, RadioOption};
use ui::shells::file_processor::{ResultView, Source, use_file_controls};
use ui::shells::generator::Edit;

use crate::remove::stop;
use crate::{Controls, kept};

const PANE: &str = "bg-grid-texture flex grow flex-col items-center justify-center gap-4 bg-black p-4 tablet:min-h-0";
const CAPTION: &str = "shrink-0 text-body-sm font-medium text-gray-300";
const IMAGE: &str = "w-full max-w-full tablet:max-h-full tablet:w-auto";

/// `Background:`, the three choices, and the colour that `Custom` uses.
pub(crate) fn draw_controls(controls: &Controls, edit: Callback<Edit<Controls>>) -> Element {
    let options = Background::ALL
        .map(|choice| RadioOption::new(choice.value(), choice.label()))
        .to_vec();
    rsx! {
        div { class: "flex w-full shrink-0 flex-wrap items-center justify-center gap-4",
            span { class: "text-body-sm text-gray-400", "Background:" }
            RadioGroup {
                aria_label: "Background",
                options,
                value: controls.background.value().to_owned(),
                on_change: move |value: String| {
                    if let Some(choice) = Background::from_value(&value) {
                        edit.call(
                            Box::new(move |controls: &mut Controls| controls.background = choice),
                        );
                    }
                },
            }
            ColorInput {
                aria_label: "Custom background color",
                disabled: controls.background != Background::Custom,
                value: controls.colour.clone(),
                on_input: move |colour: String| {
                    edit.call(Box::new(move |controls: &mut Controls| controls.colour = colour));
                },
            }
        }
    }
}

pub(crate) fn draw_source(source: &Source) -> Element {
    rsx! {
        Original { url: source.preview_url().map(str::to_owned) }
    }
}

#[component]
fn Original(url: Option<String>) -> Element {
    // The shell takes its panes down when the dialog closes, and the cut-out of
    // the old file goes with them, as `main`'s `onAfterClose` drops it.
    use_drop(|| kept::forget(stop));
    rsx! {
        div { class: PANE, "aria-live": "polite",
            p { class: CAPTION, "Original" }
            if let Some(url) = url {
                picture { class: "flex size-full grow flex-col items-center justify-center gap-4 tablet:max-h-full tablet:overflow-y-auto",
                    img { class: IMAGE, alt: "original", src: "{url}" }
                }
            }
        }
    }
}

/// While a run is awaited, that it is; then the cut-out; and nothing for a run
/// that failed, whose reason is in the status slot.
pub(crate) fn draw_result(view: &ResultView<'_>) -> Element {
    if view.pending {
        return rsx! {
            div {
                class: "flex grow flex-col items-center justify-center gap-3",
                "aria-live": "polite",
                NotoEmoji { emoji: Emoji::Robot, size: 120 }
                p { class: "text-body-sm text-gray-400", "Removing background..." }
            }
        };
    }
    match view.url {
        Some(url) => rsx! {
            CutOut { url: url.to_owned() }
        },
        None => rsx! {},
    }
}

#[component]
fn CutOut(url: String) -> Element {
    let transparent = use_file_controls::<Controls>().get().background == Background::Transparent;
    rsx! {
        div { class: PANE, "aria-live": "polite",
            p { class: CAPTION, "Result" }
            // The squares show through a transparent cut-out, as on `main`.
            picture {
                class: "flex size-full grow flex-col items-center justify-center gap-4 rounded tablet:max-h-full tablet:overflow-y-auto",
                class: if transparent { "bg-[repeating-conic-gradient(#808080_0%_25%,transparent_0%_50%)] bg-[length:16px_16px]" },
                img { class: IMAGE, alt: "result", src: "{url}" }
            }
        }
    }
}
