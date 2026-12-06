//! What the Tool draws above the queue, `main`'s `ImageResizer.tsx` settings:
//! the two size boxes, the mode, the format and the quality, and what each mode
//! and format says under them.

use dioxus::prelude::*;
use logic_image_convert::{format_of, quality_options};
use logic_image_resize::{
    MODES, Mode, ORIGINAL, ORIGINAL_LABEL, parse_dimension, quality_note, shows_quality,
};
use ui::components::text_field::{FieldType, TextField};
use ui::primitives::select::{Select, SelectOption};
use ui::shells::generator::Edit;

use crate::Controls;
use crate::writable::writable;

pub(crate) fn draw_controls(controls: &Controls, edit: Callback<Edit<Controls>>) -> Element {
    let mode = controls.mode;
    rsx! {
        div { class: "flex w-full flex-col gap-2 tablet:flex-row tablet:items-end",
            div { class: "flex w-full gap-2 tablet:w-2/5 tablet:shrink-0",
                SizeBox {
                    side: Side::Width,
                    label: mode.width_label(),
                    value: controls.width,
                    edit,
                }
                SizeBox {
                    side: Side::Height,
                    label: mode.height_label(),
                    value: controls.height,
                    edit,
                }
            }
            div { class: "grid w-full grid-cols-1 gap-2 tablet:grid-cols-3",
                ModeSelect { mode, edit }
                FormatSelect { format: controls.format.clone(), edit }
                QualitySelect {
                    quality: controls.quality.clone(),
                    live: shows_quality(&controls.format),
                    edit,
                }
            }
        }
        p { class: "text-body-xs text-gray-500", "{mode.hint()}" }
        if let Some(note) = quality_note(&controls.format) {
            p { class: "text-body-xs text-gray-500", "{note}" }
        }
    }
}

/// The side of the box a size box sets.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Width,
    Height,
}

/// A size box: `main`'s `FieldForm` with a `number` type, which holds what the
/// text reads as (`parseDimension`) and shows that back.
#[component]
fn SizeBox(
    side: Side,
    label: &'static str,
    value: Option<f64>,
    edit: Callback<Edit<Controls>>,
) -> Element {
    let (name, placeholder) = match side {
        Side::Width => ("width", "1920"),
        Side::Height => ("height", "1080"),
    };
    rsx! {
        TextField {
            label,
            name,
            placeholder,
            field_type: FieldType::Number,
            value: value.map_or_else(String::new, |size| format!("{size}")),
            on_input: move |text: String| {
                let size = parse_dimension(&text);
                edit.call(
                    Box::new(move |controls: &mut Controls| match side {
                        Side::Width => controls.width = size,
                        Side::Height => controls.height = size,
                    }),
                );
            },
        }
    }
}

#[component]
fn ModeSelect(mode: Mode, edit: Callback<Edit<Controls>>) -> Element {
    let options: Vec<SelectOption> = MODES
        .into_iter()
        .map(|mode| SelectOption::new(mode.value(), mode.label()))
        .collect();
    rsx! {
        Select {
            aria_label: "Resize mode",
            options,
            value: Some(mode.value().to_owned()),
            on_change: move |picked: String| {
                if let Some(picked) = Mode::from_value(&picked) {
                    edit.call(Box::new(move |controls: &mut Controls| controls.mode = picked));
                }
            },
        }
    }
}

/// "Keep original format", then the formats this browser writes, as `main`'s
/// `ImageFormatSelectInput` with `includeOriginal`.
#[component]
fn FormatSelect(format: String, edit: Callback<Edit<Controls>>) -> Element {
    let writes = use_resource(writable);
    let options: Vec<SelectOption> = std::iter::once(SelectOption::new(ORIGINAL, ORIGINAL_LABEL))
        .chain(writes.read().iter().flatten().filter_map(|mime_type| {
            format_of(mime_type).map(|each| SelectOption::new(each.mime_type, each.label))
        }))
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

/// The quality, which `main` shows as 100% (`1`) while it is not live.
#[component]
fn QualitySelect(quality: String, live: bool, edit: Callback<Edit<Controls>>) -> Element {
    let shown = if live { quality } else { "1".to_owned() };
    let options: Vec<SelectOption> = quality_options()
        .into_iter()
        .map(|(value, label)| SelectOption::new(value, label))
        .collect();
    rsx! {
        Select {
            disabled: !live,
            value: Some(shown),
            on_change: move |picked: String| {
                edit.call(Box::new(move |controls: &mut Controls| controls.quality = picked));
            },
            options,
            aria_label: "Image quality",
            placeholder: "Select image quality",
        }
    }
}
