//! What the Tool draws, in the order `main` lays it out: the picker and the
//! image with the colour under the pointer, then the palette of the colours
//! clicked. A swatch's colour is set as a style property (ADR-0034 §11), which
//! the browser parses as a colour.

use dioxus::prelude::*;
use logic_color_picker::{PALETTE_LIMIT, Palette, PickedColor, Swatch};
use platform::file::FileRef;
use ui::components::button::Button;
use ui::components::copy_button::CopyButton;
use ui::shells::file_processor::Picker;

mod picture;

use picture::Picture;

use crate::session::Point;

/// The button that empties the palette.
const CLEAR: &str = "Clear Palette";

/// What the palette says while it has no colour.
const PROMPT: &str = "Click on the image to pick colors";

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    url: Option<String>,
    hover: Option<PickedColor>,
    palette: Palette,
    on_files: Callback<Vec<FileRef>>,
    on_pick: EventHandler<Point>,
    on_hover: EventHandler<Point>,
    on_clear: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex size-full grow flex-col gap-6 tablet:flex-row",
                div { class: "flex min-h-0 min-w-0 flex-1 flex-col gap-4",
                    Picker {
                        label: "Select Image",
                        name: "image-color-picker",
                        accept: "image/*",
                        on_files,
                    }
                    if let Some(url) = url {
                        Picture { url, on_pick, on_hover }
                    }
                    if let Some(color) = hover {
                        div { class: "flex items-center gap-2",
                            div {
                                class: "size-6 rounded border border-gray-700",
                                background_color: "{color.hex}",
                            }
                            span { class: "font-mono text-body-xs text-gray-400", "{color.hex}" }
                        }
                    }
                }
                div { class: "border-t-2 border-dashed border-gray-900 tablet:border-t-0 tablet:border-l-2" }
                div {
                    class: "flex min-h-0 min-w-0 flex-1 flex-col gap-4",
                    "aria-live": "polite",
                    span { class: "text-body-xs font-medium text-gray-400",
                        "Palette ({palette.len()}/{PALETTE_LIMIT})"
                    }
                    if palette.is_empty() {
                        p { class: "text-body-sm text-gray-500", "{PROMPT}" }
                    } else {
                        div { class: "flex flex-col gap-2 overflow-auto",
                            for swatch in palette.swatches() {
                                Entry {
                                    key: "{swatch.id}",
                                    swatch: swatch.clone(),
                                }
                            }
                        }
                        Button { on_click: move |()| on_clear.call(()), "{CLEAR}" }
                    }
                }
            }
        }
    }
}

/// One colour picked: its swatch, and each format with its copy button.
#[component]
fn Entry(swatch: Swatch) -> Element {
    let PickedColor { hex, rgb, hsl } = swatch.color;
    rsx! {
        div { class: "flex items-center gap-3 rounded border border-gray-800 bg-gray-950 p-2",
            div { class: "size-10 shrink-0 rounded", background_color: "{hex}" }
            div { class: "flex flex-col gap-0.5",
                Format { label: "HEX", value: hex.clone(), strong: true }
                Format { label: "RGB", value: rgb, strong: false }
                Format { label: "HSL", value: hsl, strong: false }
            }
        }
    }
}

/// A colour in one format, with its copy button. The first of them, the HEX,
/// is lighter than the others.
#[component]
fn Format(label: &'static str, value: String, strong: bool) -> Element {
    let tone = if strong {
        "text-gray-200"
    } else {
        "text-gray-400"
    };
    rsx! {
        div { class: "flex items-center gap-1",
            span { class: "font-mono text-body-xs {tone}", "{value}" }
            CopyButton { label, value }
        }
    }
}

#[cfg(test)]
mod tests;
