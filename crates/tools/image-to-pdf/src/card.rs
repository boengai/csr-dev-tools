//! The card of an image, `main`'s `ImageCard`: its picture, name, page and
//! size, and the button that turns it.

use dioxus::prelude::*;
use ui::kits::sortable_pdf::{ThumbCard, ThumbFit};

/// A size in bytes as `main`'s `formatFileSize` says it: bytes under 1 KB as
/// they are, then KB, then MB, each with one decimal.
pub(crate) fn file_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    if bytes < KB {
        return format!("{bytes} B");
    }
    let (unit, name) = if bytes < KB * KB {
        (KB, "KB")
    } else {
        (KB * KB, "MB")
    };
    // Tenths, rounded half up as `toFixed(1)` rounds a size a binary fraction
    // holds exactly, which `{:.1}` would round to even.
    let tenths = (u128::from(bytes) * 10 + u128::from(unit) / 2) / u128::from(unit);
    format!("{}.{} {name}", tenths / 10, tenths % 10)
}

#[component]
pub(crate) fn ImageCard(
    id: String,
    name: String,
    size: u64,
    /// The thumbnail's URL.
    src: String,
    /// Degrees the image is turned by.
    rotation: u16,
    /// The card's place in the grid, from 1.
    page: usize,
    on_remove: EventHandler<()>,
    on_rotate: EventHandler<()>,
) -> Element {
    rsx! {
        ThumbCard {
            id,
            alt: name.clone(),
            src,
            remove_label: "Remove {name}",
            on_remove,
            fit: ThumbFit::Cover,
            rotation,
            div { class: "flex items-center justify-between gap-1 text-body-xs",
                span { class: "truncate text-gray-300", title: "{name}", "{name}" }
            }
            div { class: "flex items-center justify-between text-body-xs text-gray-500",
                span { "Page {page}" }
                span { {file_size(size)} }
            }
            // A raw button: a 24 px circle shown on hover or when the keyboard is in the card, beside the part
            // of the card that is taken hold of.
            button {
                class: "hover:bg-blue-600 absolute -top-2 -left-2 grid h-6 w-6 place-items-center rounded-full bg-gray-800 text-gray-300 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100 hover:text-white focus-visible:opacity-100",
                r#type: "button",
                title: "Rotation: {rotation}°",
                "aria-label": "Rotate {name}",
                onclick: move |_| on_rotate.call(()),
                "↻"
            }
        }
    }
}
