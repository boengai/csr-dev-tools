//! The preview of a compiled PDF, `main`'s `PdfBytesPreview`: every page drawn
//! by pdf.js, one under another.

use bridges::pdfjs;
use dioxus::prelude::*;

use super::bytes::PdfBytes;
use super::pages::Thumbnail;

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

/// Every page of `bytes` drawn, or why they were not. The document is closed
/// when this ends, and when the future is dropped, which is what a newer
/// buffer, or closing the Tool, does to a draw that is not done.
async fn draw(bytes: &PdfBytes) -> Result<Vec<Thumbnail>, String> {
    let doc = pdfjs::open(
        &platform::bridges::PDFJS.to_string(),
        &platform::bridges::PDFJS_WORKER.to_string(),
        bytes.as_slice(),
    )
    .await
    .map_err(|error| error.to_string())?;
    let mut pages = Vec::new();
    for index in 0..doc.page_count() {
        let page = doc
            .render_page(index, PREVIEW_SCALE)
            .await
            .map_err(|error| error.to_string())?;
        pages.push(Thumbnail::of_png(&page.png).ok_or("Failed to render preview")?);
    }
    // The pages are drawn, and nothing is left to do if it will not close.
    drop(doc.close().await);
    Ok(pages)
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
            return;
        }
        let result = draw(&bytes).await;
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
