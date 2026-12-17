//! What the Tool draws around the crop box: the aspect presets with the size of
//! the crop, the image to crop, and the result (`ImageCropper.tsx`).

use dioxus::prelude::*;
use logic_image_crop::{Aspect, CropState};
use ui::components::toggle_button::{ToggleButton, ToggleVariant};
use ui::shells::file_processor::{ResultView, Source};
use ui::shells::generator::Edit;

use crate::pane::CropPane;

/// The presets, then, once there is a crop, its size in the file's pixels.
pub(crate) fn draw_controls(state: &CropState, edit: Callback<Edit<CropState>>) -> Element {
    rsx! {
        div { class: "flex shrink-0 flex-wrap items-center justify-center gap-2",
            for aspect in Aspect::ALL {
                ToggleButton {
                    key: "{aspect.label()}",
                    pressed: state.aspect == aspect,
                    variant: ToggleVariant::Subtle,
                    on_click: move |()| {
                        edit.call(Box::new(move |state: &mut CropState| state.choose(aspect)));
                    },
                    "{aspect.label()}"
                }
            }
            if let Some(region) = state.region {
                span { class: "h-5 w-px bg-gray-700" }
                span {
                    "aria-live": "polite",
                    class: "text-body-xs text-gray-500",
                    "Size: {region.width} x {region.height} px"
                }
            }
        }
    }
}

/// The image with the crop box over it. A file the browser could not make a URL
/// for is not shown, and its run says why there is no result.
pub(crate) fn draw_source(source: &Source) -> Element {
    let Some(url) = source.preview_url() else {
        return rsx! {};
    };
    let natural = (source.width(), source.height());
    rsx! {
        CropPane { key: "{url}", url: url.to_owned(), natural }
    }
}

const PANE: &str = "bg-grid-texture flex grow flex-col items-center justify-center gap-3 overflow-auto bg-black p-4";

/// The cut-out, dimmed while a run is awaited, or what to do to get one.
pub(crate) fn draw_result(view: &ResultView<'_>) -> Element {
    rsx! {
        div { class: PANE, "aria-live": "polite",
            p { class: "shrink-0 text-body-sm font-medium text-gray-300", "Cropped" }
            if let Some(url) = view.url {
                img {
                    class: "max-h-[65vh] max-w-full object-contain transition-opacity",
                    class: if view.pending { "opacity-50" },
                    alt: "Cropped result",
                    src: "{url}",
                }
            } else {
                p { class: "text-center text-body-xs text-gray-500",
                    "Drag on the image to choose the area to keep."
                }
            }
        }
    }
}
