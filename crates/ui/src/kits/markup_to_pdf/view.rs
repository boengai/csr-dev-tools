//! What the Tool draws: the frame, the status slot, the source and what it makes.

use bridges::SanitizedMarkup;
use dioxus::prelude::*;
use std::rc::Rc;

use super::MarkupToPdfProps;
use super::compiler::typst;
use super::pipeline::use_pipeline;
use super::preview::PdfSvgPreview;
use crate::components::code_field::CodeField;
use crate::components::split_panel::SplitPanel;
use crate::components::tool_status::ToolStatus;
use crate::frame::tool_frame::ToolFrame;
use crate::kits::sortable_pdf::{DownloadPdfButton, PdfBytes};
use crate::saved_text::use_saved_text;

/// The Tool. Its state is here, above the frame, so that closing the dialog can
/// clear it, and the worker lasts as long as the Tool is on the page.
#[component]
pub(super) fn Converter(tool: MarkupToPdfProps) -> Element {
    let mut text = use_saved_text(tool.storage_key);
    let pipeline = use_pipeline(move || text.get(), tool.to_markdown, typst);
    let mut fault = use_signal(|| None::<String>);
    let outcome = pipeline.outcome();
    let registered = tool.tool.tool();
    rsx! {
        ToolFrame {
            title: registered.name.to_owned(),
            description: Some(registered.description.to_owned()),
            triggers: vec!["Convert"],
            on_reset: move |()| {
                fault.set(None);
                text.set(String::new());
                pipeline.changed("");
            },
            Screen {
                label: tool.source_label,
                name: tool.source_name,
                placeholder: tool.placeholder,
                filename_slug: tool.filename_slug,
                source: text.get(),
                fault: fault(),
                error: outcome.error,
                undrawn: outcome.undrawn,
                pages: outcome.document.pages,
                pdf: outcome.document.pdf,
                pending: pipeline.pending(),
                on_input: move |source: String| {
                    pipeline.changed(&source);
                    text.typed(source);
                },
                on_fault: move |message: String| fault.set(Some(message)),
            }
        }
    }
}

/// The dialog's body for one state: the status slot over the source and the
/// preview. `error`, the compile's, hides the download and the preview, which
/// are of another source. `undrawn`, why a page could not be drawn, hides the
/// preview alone: the PDF is the source's. `fault`, the editor's, only says its
/// message. While `pending` the PDF is of the source before the edit, so the
/// download stays on screen and focusable but unavailable (#1069). It is not
/// pending once the PDF of the source is shown, while its pages are still being
/// sanitised.
#[component]
pub(super) fn Screen(
    label: &'static str,
    name: &'static str,
    placeholder: &'static str,
    filename_slug: &'static str,
    source: String,
    fault: Option<String>,
    error: Option<String>,
    undrawn: Option<String>,
    pages: Rc<[Rc<SanitizedMarkup>]>,
    pdf: PdfBytes,
    /// The source on screen is still to be compiled.
    pending: bool,
    on_input: EventHandler<String>,
    on_fault: EventHandler<String>,
) -> Element {
    let failed = error.is_some();
    let drawn = !failed && undrawn.is_none();
    rsx! {
        div { class: "flex min-h-0 w-full grow flex-col gap-4",
            ToolStatus { error: fault.or(error).or(undrawn) }
            SplitPanel {
                input: rsx! {
                    CodeField {
                        label,
                        name,
                        placeholder,
                        value: source,
                        on_input,
                        on_fault,
                    }
                },
                output: rsx! {
                    div { class: "flex items-center justify-between gap-1",
                        div { class: "flex items-center gap-2",
                            span { class: "text-body-xs font-medium text-gray-300", "Preview" }
                            // The pane is announced as it changes; this is not,
                            // as it would be on every pause in the typing.
                            span { class: "text-body-xs text-gray-500", "aria-live": "off",
                                if pending {
                                    "Compiling…"
                                }
                            }
                        }
                        if !failed {
                            DownloadPdfButton {
                                bytes: pdf,
                                filename_slug,
                                out_of_date: pending,
                            }
                        }
                    }
                    if drawn {
                        PdfSvgPreview { pages }
                    }
                },
            }
        }
    }
}
