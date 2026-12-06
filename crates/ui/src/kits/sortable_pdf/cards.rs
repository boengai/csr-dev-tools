//! The cards of the grid: a picture, its name and place, and the badge that
//! removes it. `main`'s `PageCard`, `ImageCard` and `LoadingCard`.

use dioxus::prelude::*;

use crate::primitives::sortable_grid::{SortableCard, SortableHandle};

/// How a picture fills the square of its card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThumbFit {
    /// The whole picture is shown: a page of a PDF.
    #[default]
    Contain,
    /// The square is filled and the picture cut: an image.
    Cover,
}

impl ThumbFit {
    fn class(self) -> &'static str {
        match self {
            Self::Contain => "h-full w-full object-contain",
            Self::Cover => "h-full w-full object-cover",
        }
    }
}

/// A card with a picture in the part that is taken hold of, and the Tool's own
/// rows (`children`) under it, which may include a button that is shown over
/// the card's corner. It must be inside a
/// [`SortablePdfGrid`](super::SortablePdfGrid), and its `id` must not change
/// while it is on the page: key the card by it.
///
/// It takes no class: the `fit` and a `rotation` in degrees are the looks there
/// are (ADR-0034 §5).
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::kits::sortable_pdf::ThumbCard;
/// fn card() -> Element {
///     rsx! {
///         ThumbCard { id: "a", alt: "a", src: "blob:a", remove_label: "Remove a", on_remove: |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn ThumbCard(
    id: String,
    /// What the picture is, for a screen reader: it names the handle.
    alt: String,
    /// The picture's URL.
    src: String,
    remove_label: String,
    on_remove: EventHandler<()>,
    #[props(default)] fit: ThumbFit,
    /// Degrees a picture is turned by, for a card whose item can be rotated.
    #[props(default)]
    rotation: u16,
    children: Element,
) -> Element {
    let turn = (rotation != 0).then(|| format!("rotate({rotation}deg)"));
    rsx! {
        SortableCard { id, remove_label, on_remove,
            SortableHandle {
                img {
                    class: fit.class(),
                    alt,
                    src,
                    transform: turn,
                }
            }
            {children}
        }
    }
}

/// The card of one page of a file, `main`'s `PageCard`: the file's name, the
/// page's place in it (`p3`) and its place in the PDF to be made (`#7`).
#[component]
pub fn PageCard(
    id: String,
    file_name: String,
    /// The page's place in its file, from 0.
    page_index: u32,
    /// The thumbnail's URL.
    src: String,
    /// The card's place in the grid, from 1.
    position: usize,
    on_remove: EventHandler<()>,
) -> Element {
    let page = page_index + 1;
    rsx! {
        ThumbCard {
            id,
            alt: "{file_name} page {page}",
            src,
            remove_label: "Remove {file_name} page {page}",
            on_remove,
            div { class: "flex flex-col gap-0.5 text-body-xs",
                span { class: "truncate text-gray-300", title: "{file_name}", "{file_name}" }
                div { class: "flex items-center justify-between text-gray-500",
                    span { "p{page}" }
                    span { "#{position}" }
                }
            }
        }
    }
}

/// A file that is being read, which has a place in the grid already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadingFile {
    /// Names its card.
    pub id: u64,
    pub file_name: String,
}

impl LoadingFile {
    pub fn new(id: u64, file_name: impl Into<String>) -> Self {
        Self {
            id,
            file_name: file_name.into(),
        }
    }
}

/// The card of a file that is being read, `main`'s `LoadingCard`. It is not
/// sortable.
#[component]
pub fn LoadingCard(file_name: String) -> Element {
    rsx! {
        div {
            class: "flex w-32 flex-col items-center justify-center gap-2 rounded-lg border border-gray-800 bg-gray-950 p-2 text-body-xs text-gray-500",
            "data-slot": "loading-card",
            div { class: "grid aspect-square w-full place-items-center bg-gray-900",
                "…"
            }
            span { class: "truncate", title: "{file_name}", "{file_name}" }
            span { "Loading…" }
        }
    }
}
