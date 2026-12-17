//! The `image` output, drawn, `main`'s `ImageOutput` and the `image` branch of
//! `TransformerOutputPane`: the label, the preview or the placeholder, and a
//! Download. A Tool with a text form has its Copy and Download together in
//! the label, and Download is an icon; one without has Download under the
//! preview, as wide as the output.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::ImageView;
use super::download::download;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::field_list::Field;
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;
use crate::shells::transformer::TextForm;
use crate::shells::transformer::output::placeholder_box;

/// The output region of an image with no text form: the label, the preview and
/// a Download under it, disabled while there is no image.
pub(in crate::shells::transformer) fn image_output(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    pane(label, placeholder, rows, None)
}

/// The output region of an image with the text form `F`: Copy and an icon
/// Download in the label, with no Download under the preview. Both are there,
/// disabled, while there is no image.
pub(in crate::shells::transformer) fn image_with_text_output<F: TextForm>(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    pane(label, placeholder, rows, Some(F::LABEL))
}

fn pane(label: &str, placeholder: &str, rows: &Rc<[Field]>, text_form: Option<&str>) -> Element {
    let image = ImageView::of(rows);
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": image.is_some().then_some(""),
            "data-output-kind": "image",
            "data-slot": "tool-output",
            span { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                span { "{label}" }
                if let Some(form) = text_form {
                    CopyButton {
                        label: form.to_owned(),
                        value: image.and_then(|image| image.copy).unwrap_or_default().to_owned(),
                    }
                    ImageDownload {
                        label: label.to_owned(),
                        rows: Rc::clone(rows),
                        compact: true,
                    }
                }
            }
            if let Some(image) = image {
                div { class: "flex min-h-24 grow items-center justify-center overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4",
                    img {
                        class: "max-h-full max-w-full object-contain",
                        alt: "{image.alt}",
                        src: "{image.src}",
                    }
                }
            } else {
                {placeholder_box(placeholder)}
            }
            if text_form.is_none() {
                ImageDownload {
                    label: label.to_owned(),
                    rows: Rc::clone(rows),
                    compact: false,
                }
            }
        }
    }
}

/// A Download of the image in `rows`, named "Download `label`", and disabled
/// while there is none. The press reads the file out of the image then: the
/// toast says how it went, as `main`'s does.
#[component]
fn ImageDownload(label: String, rows: Rc<[Field]>, compact: bool) -> Element {
    let aria_label = format!("Download {label}");
    let disabled = ImageView::of(&rows).is_none();
    let on_click = move |()| {
        let Some(image) = ImageView::of(&rows) else {
            return;
        };
        let saved = download(&image, |bytes, mime_type, name| {
            platform::download::save_bytes(bytes, mime_type, name)
                .inspect_err(|error| warn!("{name} could not be saved: {error}"))
                .is_ok()
        });
        let name = image.filename;
        if saved {
            toast::success(format!("Downloaded {name}"));
        } else {
            toast::error(format!("Failed to download {name}"));
        }
    };
    if compact {
        rsx! {
            Button {
                size: ButtonSize::Small,
                variant: ButtonVariant::Text,
                disabled,
                icon: rsx! {
                    DownloadIcon { size: 14 }
                },
                aria_label,
                on_click,
            }
        }
    } else {
        rsx! {
            Button {
                variant: ButtonVariant::Primary,
                block: true,
                disabled,
                icon: rsx! {
                    DownloadIcon {}
                },
                aria_label,
                on_click,
                "Download"
            }
        }
    }
}
