//! The preview of a compiled PDF, `main`'s `PdfBytesPreview`: every page drawn
//! by pdf.js, one under another.

use dioxus::prelude::*;

use super::bytes::PdfBytes;
use super::pages::{Thumbnail, draw_pages};

/// A preview page's scale: its size in pixels over the page's in points.
const PREVIEW_SCALE: f64 = 0.6;

/// What drawing one buffer came to.
#[derive(Clone, PartialEq)]
struct Drawn {
    /// The buffer these pages are of.
    bytes: PdfBytes,
    pages: Vec<Thumbnail>,
    /// Why they are none, when the file would not be drawn.
    error: Option<String>,
}

/// The pages of `bytes`, which draw again when given another buffer. While they
/// do, the pages of the last one stay, as on `main`. `bytes` of nothing draw
/// nothing. A file pdf.js will not draw says why here, and not in the status
/// slot: it was made, and the download works.
#[component]
pub fn PdfBytesPreview(bytes: PdfBytes) -> Element {
    let mut drawn = use_signal(|| None::<Drawn>);
    // A new buffer cancels the draw of the last one.
    let _drawing = use_resource(use_reactive!(|bytes| async move {
        if bytes.is_empty() {
            // Its pages go, and their URLs with them.
            drawn.set(None);
            return;
        }
        let result = draw_pages(bytes.as_slice(), PREVIEW_SCALE).await;
        drawn.set(Some(match result {
            Ok(pages) => Drawn {
                bytes,
                pages,
                error: None,
            },
            Err(error) => Drawn {
                bytes,
                pages: Vec::new(),
                error: Some(error),
            },
        }));
    }));
    if bytes.is_empty() {
        return rsx! {};
    }
    let shown = drawn.read();
    let rendering = shown.as_ref().is_none_or(|shown| shown.bytes != bytes);
    let pages = shown.as_ref().map_or_default(|shown| shown.pages.clone());
    let error = shown
        .as_ref()
        .filter(|shown| shown.bytes == bytes)
        .and_then(|shown| shown.error.clone());
    rsx! {
        div {
            class: "flex min-h-0 grow flex-col gap-3",
            "data-slot": "pdf-preview",
            div { class: "flex items-center justify-between",
                span { class: "text-body-xs font-medium text-gray-300", "PDF preview" }
                if rendering {
                    span { class: "text-body-xs text-gray-500", "Rendering…" }
                }
            }
            if let Some(error) = error {
                p {
                    class: "text-body-xs whitespace-pre-line text-error",
                    role: "alert",
                    "{error}"
                }
            }
            div { class: "flex min-h-0 grow flex-col gap-3 overflow-auto rounded-lg border-2 border-gray-900 bg-gray-100 p-3",
                for (place, page) in pages.into_iter().enumerate() {
                    img {
                        // A page's place is its identity: the pages are drawn anew for each buffer.
                        key: "page-{place + 1}",
                        class: "mx-auto block w-full max-w-[400px] rounded shadow-md",
                        alt: "Page {place + 1}",
                        src: page.url().to_owned(),
                    }
                }
            }
        }
    }
}
