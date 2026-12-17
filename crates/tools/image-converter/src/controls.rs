//! What the Tool draws above the queue: the Format and Quality controls
//! (`ImageConvertor.tsx`, `ImageFormatSelectInput`, `ImageQualitySelectInput`).

use dioxus::prelude::*;
use logic_image_convert::{FORMATS, Format, is_lossy, quality_options};
use platform::image::Canvas;
use ui::primitives::select::{Select, SelectOption};
use ui::shells::generator::Edit;

use crate::Controls;
use crate::convert::encoder_for;

/// The two controls side by side, each half the width. The Quality control is
/// not live for a format that takes no quality.
pub(crate) fn draw_controls(controls: &Controls, edit: Callback<Edit<Controls>>) -> Element {
    rsx! {
        div { class: "grid w-full grid-cols-2 gap-2",
            FormatSelect { format: controls.format.clone(), edit }
            QualitySelect {
                quality: controls.quality.clone(),
                disabled: !is_lossy(&controls.format),
                edit,
            }
        }
    }
}

/// The formats this browser can write, `main`'s `detectEncodableImageFormats`:
/// a type it cannot write comes back from `toBlob` as PNG, so each is asked for
/// on a canvas of one pixel and kept if it comes back as itself.
async fn encodable_formats() -> Vec<Format> {
    let mut found = Vec::new();
    for format in FORMATS {
        if writes(format).await {
            found.push(format);
        }
    }
    found
}

async fn writes(format: Format) -> bool {
    let (Some(kind), Ok(canvas)) = (encoder_for(format.mime_type), Canvas::new(1, 1)) else {
        return false;
    };
    canvas
        .encode(kind, None)
        .await
        .is_ok_and(|encoded| encoded.mime_type == format.mime_type)
}

#[component]
fn FormatSelect(format: String, edit: Callback<Edit<Controls>>) -> Element {
    let encodable = use_resource(encodable_formats);
    let options: Vec<SelectOption> = encodable
        .read()
        .iter()
        .flatten()
        .map(|format| SelectOption::new(format.mime_type, format.label))
        .collect();
    rsx! {
        Select {
            aria_label: "Image format",
            placeholder: "Select image format",
            options,
            value: Some(format),
            on_change: move |picked: String| {
                edit.call(Box::new(move |controls: &mut Controls| controls.format = picked));
            },
        }
    }
}

#[component]
fn QualitySelect(quality: String, disabled: bool, edit: Callback<Edit<Controls>>) -> Element {
    let options: Vec<SelectOption> = quality_options()
        .into_iter()
        .map(|(value, label)| SelectOption::new(value, label))
        .collect();
    rsx! {
        Select {
            aria_label: "Image quality",
            placeholder: "Select image quality",
            options,
            value: Some(quality),
            disabled,
            on_change: move |picked: String| {
                edit.call(Box::new(move |controls: &mut Controls| controls.quality = picked));
            },
        }
    }
}
