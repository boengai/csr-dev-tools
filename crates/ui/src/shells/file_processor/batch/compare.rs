//! The big side-by-side comparison, `main`'s `FileCompare` and `FileThumbnail`:
//! Original ┊ Result, filling the output pane from tablet width.

use dioxus::prelude::*;

use super::file::Item;
use super::format::{details, dimensions, file_size};

/// One side of the comparison, `main`'s `FileProcessorComparePane`.
pub(super) struct Pane<'a> {
    pub(super) caption: String,
    pub(super) url: Option<&'a str>,
    /// What is shown is of an earlier input.
    pub(super) stale: bool,
    /// What takes the image's place while there is none.
    pub(super) status: Option<&'static str>,
    pub(super) details: Option<String>,
}

/// The file as it was added: its name, its size in pixels and in bytes, under
/// the image.
pub(super) fn original_pane(item: &Item) -> Pane<'_> {
    Pane {
        caption: "Original".to_owned(),
        url: item.url(),
        stale: false,
        status: None,
        details: Some(details([
            Some(item.name.clone()),
            dimensions(item.width(), item.height()),
            Some(file_size(item.size)),
        ])),
    }
}

/// An image a row shows: a square thumbnail, or a grey square until the file has
/// been read.
pub(super) fn thumb(url: Option<&str>, alt: &str) -> Element {
    match url {
        Some(url) => rsx! {
            img {
                class: "size-15 shrink-0 rounded-sm object-cover",
                alt: "{alt}",
                src: "{url}",
            }
        },
        None => rsx! {
            div { class: "size-15 shrink-0 rounded-sm bg-gray-800" }
        },
    }
}

fn side(pane: &Pane<'_>, alt: &'static str) -> Element {
    let Pane {
        caption,
        url,
        stale,
        status,
        details,
    } = pane;
    rsx! {
        figure { class: "flex min-h-0 min-w-0 flex-1 flex-col items-center gap-3 p-4",
            figcaption { class: "shrink-0 text-body-sm font-medium text-gray-300", "{caption}" }
            div { class: "flex min-h-0 w-full grow items-center justify-center",
                if let Some(url) = url {
                    div {
                        class: "flex size-full items-center justify-center transition-opacity",
                        class: if *stale { "opacity-50" },
                        img {
                            class: "max-h-[30vh] max-w-full object-contain tablet:max-h-full",
                            alt,
                            src: "{url}",
                        }
                    }
                } else if let Some(status) = status {
                    p { class: "text-center text-body-xs text-gray-500", "{status}" }
                }
            }
            if let Some(details) = details.as_ref().filter(|details| !details.is_empty()) {
                span { class: "shrink-0 text-center text-body-xs text-gray-500", "{details}" }
            }
        }
    }
}

/// The original and the result, with a dashed line between them: down on a
/// phone, across from tablet width.
pub(super) fn compare(label: &str, busy: bool, original: &Pane<'_>, result: &Pane<'_>) -> Element {
    rsx! {
        section {
            class: "bg-grid-texture flex shrink-0 flex-col rounded-sm bg-black tablet:min-h-0 tablet:min-w-0 tablet:shrink tablet:grow tablet:flex-row",
            "aria-busy": busy.then_some("true"),
            "aria-label": "{label}",
            {side(original, "original")}
            div { class: "h-0 w-full shrink-0 border-t-2 border-dashed border-gray-700 tablet:h-full tablet:w-0 tablet:border-t-0 tablet:border-l-2" }
            {side(result, "result")}
        }
    }
}
