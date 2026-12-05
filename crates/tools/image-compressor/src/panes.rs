//! What the Tool draws: the quality control, the original, and the compressed
//! image with what it saved (`ImageCompressor.tsx`).

use dioxus::prelude::*;
use logic_image_base64::format_file_size;
use logic_image_compress::{
    MAX_QUALITY, MIN_QUALITY, percent_smaller, quality_from_text, quality_text,
};
use ui::primitives::slider::Slider;
use ui::shells::file_processor::{ResultView, Source};
use ui::shells::generator::Edit;

use crate::Controls;

/// `Quality (80)`, a slider from 1 to 100, whose text is read as `main` reads it.
pub(crate) fn draw_controls(controls: &Controls, edit: Callback<Edit<Controls>>) -> Element {
    rsx! {
        div { class: "shrink-0",
            Slider {
                label: format!("Quality ({})", quality_text(controls.quality)),
                min: MIN_QUALITY,
                max: MAX_QUALITY,
                value: quality_text(controls.quality),
                on_change: move |text: String| {
                    edit.call(
                        Box::new(move |controls: &mut Controls| {
                            controls.quality = quality_from_text(&text);
                        }),
                    );
                },
            }
        }
    }
}

const PANE: &str = "bg-grid-texture flex grow flex-col items-center justify-center gap-3 overflow-auto bg-black p-4";

/// The original, with its name, its size and the file's.
pub(crate) fn draw_source(source: &Source) -> Element {
    let name = source.name();
    let size = (source.width() > 0 && source.height() > 0)
        .then(|| format!("{}x{}", source.width(), source.height()));
    let details = [
        Some(name.to_owned()),
        size,
        Some(format_file_size(source.size())),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" — ");
    rsx! {
        div { class: PANE,
            p { class: "shrink-0 text-body-sm font-medium text-gray-300", "Original" }
            if let Some(url) = source.preview_url() {
                img {
                    class: "max-h-[50vh] max-w-full object-contain",
                    alt: "Original",
                    src: "{url}",
                }
            }
            p { class: "shrink-0 text-center text-body-xs text-gray-500", "{details}" }
        }
    }
}

/// The compressed image, dimmed while a run is awaited, and the sizes before
/// and after with the saving, or "No reduction".
pub(crate) fn draw_result(view: &ResultView<'_>) -> Element {
    let waiting = if view.pending {
        "Compressing…"
    } else {
        "Pick a quality to compress."
    };
    rsx! {
        div { class: PANE, "aria-live": "polite",
            p { class: "shrink-0 text-body-sm font-medium text-gray-300", "Compressed" }
            if let (Some(url), Some(file)) = (view.url, view.result) {
                img {
                    class: "max-h-[50vh] max-w-full object-contain transition-opacity",
                    class: if view.pending { "opacity-50" },
                    alt: "Compressed",
                    src: "{url}",
                }
                {saving(view.source.size(), u64::try_from(file.bytes.len()).unwrap_or(u64::MAX))}
            } else {
                p { class: "text-center text-body-xs text-gray-500", "{waiting}" }
            }
        }
    }
}

/// `5.0 KB → 2.0 KB` and `60% smaller`.
fn saving(before: u64, after: u64) -> Element {
    let sizes = format!("{} → {}", format_file_size(before), format_file_size(after));
    rsx! {
        p { class: "shrink-0 text-center text-body-sm text-gray-300",
            "{sizes}"
            if let Some(percent) = percent_smaller(before, after) {
                span { class: "ml-2 text-success", "{percent}% smaller" }
            } else {
                span { class: "ml-2 text-warning", "No reduction" }
            }
        }
    }
}
