//! The layout of `SortablePdfShell`: the status slot, the cards, and the PDF
//! they make.

use dioxus::prelude::*;
use platform::file::FileRef;

use super::bag::skipped_notice;
use super::bytes::CompiledPdf;
use super::download::DownloadPdfButton;
use super::pages::warm_pdfjs;
use super::preview::PdfBytesPreview;
use crate::components::split_panel::SplitPanel;
use crate::components::tool_status::ToolStatus;
use crate::shells::file_processor::Picker;

/// What a Tool of N files and one PDF is made of, `main`'s `SortablePdfShell`
/// without its compile: the status slot above two panes. On the left an upload
/// button and the Tool's cards (`children`, usually a
/// [`SortablePdfGrid`](super::SortablePdfGrid)); on the right the Tool's
/// `controls`, the download and the preview of `bytes`.
///
/// The Tool says where its compile stands. `error`, the compile's message,
/// goes to the status slot, and hides the download, the preview and the
/// controls, so that no one downloads what the cards no longer make. `skipped`
/// are the names of the files the Tool did not take (the bag's), and
/// `compile_skipped` those the compile left out of `bytes` (a file that needs a
/// password); both are one notice, which an error replaces. `bytes` that are
/// out of date, from the render of an edit until the compile of it lands, keep
/// the button and the preview on screen, and the button does nothing. A Tool
/// with no file to add yet passes `bytes` of nothing, which `main` pairs with
/// an empty items list.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::kits::sortable_pdf::{Compiled, PageGrid, SortablePdfLayout, use_pdf_compile, use_pdf_pages};
/// fn combine() -> Element {
///     let pages = use_pdf_pages();
///     let compile = use_pdf_compile(
///         move || pages.bag().items(),
///         Vec::is_empty,
///         |_pages| async move { Ok(Compiled::default()) },
///     );
///     rsx! {
///         SortablePdfLayout {
///             accept: "application/pdf",
///             bytes: compile.bytes(),
///             compile_skipped: compile.skipped(),
///             error: compile.error(),
///             filename_slug: "combined",
///             on_files: move |files| pages.add(files),
///             skipped: pages.bag().skipped(),
///             upload_label: "Select PDF files",
///             upload_name: "combine-pdf-source",
///             PageGrid { pages }
///         }
///     }
/// }
/// ```
#[component]
pub fn SortablePdfLayout(
    /// The compile's message, or `None` while it is well.
    error: Option<String>,
    /// What the picker offers: `application/pdf`.
    accept: &'static str,
    /// What the Tool compiled for the cards, and whether they have changed
    /// since: a PDF that is out of date stays on screen, and its download is
    /// unavailable. A [`PdfBytes`](super::PdfBytes) is one that is not.
    #[props(into)]
    bytes: CompiledPdf,
    /// Goes in the download's name: `csr-dev-tools_<slug>_<time>.pdf`.
    filename_slug: String,
    /// The files picked or dropped, which the Tool holds to its kinds.
    on_files: Callback<Vec<FileRef>>,
    #[props(default)] skipped: Vec<String>,
    /// The files the compile left out of `bytes`.
    #[props(default)]
    compile_skipped: Vec<String>,
    upload_label: String,
    /// The picker's `name`.
    upload_name: String,
    /// Shown above the download, whether or not anything is compiled yet.
    controls: Option<Element>,
    children: Element,
) -> Element {
    let failed = error.is_some();
    // A file the compile left out would just be missing from the download: the
    // notice says so. A failed compile's list is stale and goes with its bytes.
    let notice = {
        let mut named = skipped;
        if !failed {
            named.extend(compile_skipped);
        }
        skipped_notice(&named)
    };
    rsx! {
        div { class: "flex min-h-0 w-full grow flex-col gap-4",
            ToolStatus { error, notices: notice.into_iter().collect::<Vec<_>>() }
            SplitPanel {
                input: rsx! {
                    Picker {
                        label: upload_label,
                        name: upload_name,
                        accept,
                        multiple: true,
                        on_open: move |()| warm_pdfjs(),
                        on_files,
                    }
                    {children}
                },
                output: rsx! {
                    if !failed {
                        div { class: "flex items-center justify-between gap-2",
                            div { class: "flex-1", {controls} }
                            if !bytes.is_empty() {
                                DownloadPdfButton {
                                    bytes: bytes.pdf().clone(),
                                    filename_slug,
                                    out_of_date: bytes.out_of_date(),
                                }
                            }
                        }
                        if !bytes.is_empty() {
                            PdfBytesPreview { bytes: bytes.pdf().clone() }
                        }
                    }
                },
            }
        }
    }
}
