//! The Tool's body: the pages, the PDF they make, and what is drawn for both.

use std::rc::Rc;

use dioxus::prelude::*;
use ui::kits::sortable_pdf::{PageGrid, SortablePdfLayout, use_pdf_compile, use_pdf_pages};

use crate::combine::{Kept, keep_only};
use crate::host;

/// What the grid says while it holds no page, as `main`'s `EmptyHint`.
#[component]
pub(crate) fn EmptyHint() -> Element {
    rsx! {
        div { class: "flex grow flex-col items-center justify-center gap-2 rounded-lg border-2 border-dashed border-gray-800 p-8 text-center text-body-xs text-gray-500",
            p { class: "text-body-sm text-gray-300", "No PDFs added yet" }
            p { "Use \"Select PDF files\" above to add one or more." }
            p {
                "Each page becomes a draggable card you can re-order before downloading the combined result."
            }
        }
    }
}

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Body() -> Element {
    let pages = use_pdf_pages();
    // What the merge learns of a file lasts as long as the Tool, as `main`'s
    // `WeakMap` of decrypted files lasts as long as the `File`.
    let kept = use_hook(Kept::default);
    // A removed file is let go at once, not at the next merge: with the last
    // card gone there is none.
    let held = Rc::clone(&kept);
    use_effect(move || {
        let items = pages.bag().items();
        keep_only(&held, items.iter().map(|item| item.file_id));
    });
    let compile = use_pdf_compile(
        move || pages.bag().items(),
        Vec::is_empty,
        move |items| {
            let kept = Rc::clone(&kept);
            async move { host::run(items, &kept).await }
        },
    );
    rsx! {
        SortablePdfLayout {
            accept: "application/pdf",
            bytes: compile.bytes(),
            compile_skipped: compile.skipped(),
            error: compile.error(),
            filename_slug: "combined",
            on_files: move |files| pages.add(files),
            skipped: pages.bag().skipped(),
            upload_label: "Select PDF files",
            upload_name: "combine-pdf-source",
            PageGrid {
                pages,
                empty: rsx! {
                    EmptyHint {}
                },
            }
        }
    }
}
