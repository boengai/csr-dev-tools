//! The `image` output, drawn: the label, the preview in a box, and a Download
//! button for each file.

use crate::primitives::toast;
use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::image::{ImageOutput, Picture, PictureDownload, Pressed};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::icons::DownloadIcon;

/// The output region (`data-slot="tool-output"`): the label, then the preview
/// and its Downloads, or the placeholder in a box while there is no preview.
pub(super) fn image_output(output: &ImageOutput, made: &Picture) -> Element {
    let empty = made.src.is_empty();
    rsx! {
        div {
            class: "flex min-h-0 w-full grow flex-col",
            "data-has-value": (!empty).then_some(""),
            "data-output-kind": "image",
            "data-slot": "tool-output",
            section {
                class: "flex min-h-0 w-full grow flex-col gap-2",
                "aria-label": "{output.label}",
                div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                    span { "{output.label}" }
                }
                if empty {
                    div { class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                        span { class: "text-gray-600", "{output.placeholder}" }
                    }
                } else {
                    div { class: "flex min-h-24 grow items-center justify-center overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4",
                        img {
                            class: "max-h-full max-w-full object-contain",
                            alt: "{made.alt}",
                            src: "{made.src}",
                        }
                    }
                    div { class: "flex flex-wrap gap-2",
                        for (index, download) in made.downloads.iter().enumerate() {
                            DownloadButton {
                                key: "{download.filename}",
                                download: download.clone(),
                                primary: index == 0,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One Download. The file is built on the press; the toast says how it went.
#[component]
fn DownloadButton(download: PictureDownload, primary: bool) -> Element {
    let label = download.label;
    let on_click = move |()| {
        let download = download.clone();
        // Not the button's task: a live edit that renames the file or clears the
        // preview replaces the button, and the file asked for is still saved, as
        // on `main`, where the click's promise outlives the button.
        spawn_forever(async move {
            let saved = |bytes: &[u8], mime_type: &str, name: &str| {
                platform::download::save_bytes(bytes, mime_type, name)
                    .inspect_err(|error| warn!("a file could not be saved: {error}"))
                    .is_ok()
            };
            match download.press(saved).await {
                Pressed::Saved(name) => toast::success(format!("Downloaded {name}")),
                Pressed::Failed(name) => toast::error(format!("Failed to create {name}")),
            }
        });
    };
    rsx! {
        Button {
            size: ButtonSize::Small,
            variant: if primary { ButtonVariant::Primary } else { ButtonVariant::Default },
            icon: rsx! {
                DownloadIcon { size: 14 }
            },
            on_click,
            "{label}"
        }
    }
}
