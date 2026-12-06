//! The work area after a file is added: the input pane, with the image and the
//! button to choose another under it, and the output pane
//! (`docs/ux/file-processor.md`). `main`'s `FileProcessorWorkArea` and
//! `FileTextOutputs`.

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::props::{DrawSource, Source, TextBlock};
use super::upload::Picker;
use crate::components::copy_button::CopyButton;

/// What the work area draws besides the image: what the Tool made of it, and
/// the words the shell takes from the Tool.
pub(super) struct Work<'a> {
    pub(super) source: &'a Source,
    pub(super) draw: DrawSource,
    pub(super) noun: &'static str,
    pub(super) accept: &'static str,
    pub(super) placeholder: &'static str,
    pub(super) blocks: Rc<[TextBlock]>,
    pub(super) on_files: Callback<Vec<FileRef>>,
}

/// The input pane, then the output pane: left and right from tablet width,
/// stacked below it.
pub(super) fn work_area(work: Work<'_>) -> Element {
    let Work {
        source,
        draw,
        noun,
        accept,
        placeholder,
        blocks,
        on_files,
    } = work;
    panes(Panes {
        input: draw(source),
        picker: picker(noun, accept, on_files),
        output: text_blocks(&blocks, placeholder),
        output_footer: None,
        rail: false,
    })
}

/// What fills the two panes of the work area.
pub(super) struct Panes {
    /// The image, as the Tool draws it.
    pub(super) input: Element,
    /// The button that swaps the image, under it.
    pub(super) picker: Element,
    /// What the Tool made of the image.
    pub(super) output: Element,
    /// Under the output: Download, for a Tool that makes a file.
    pub(super) output_footer: Option<Element>,
    /// The input pane is a rail of a fixed width, for a list of files, where
    /// otherwise it takes half the width.
    pub(super) rail: bool,
}

/// The button to choose another image: it swaps the image without closing,
/// since closing goes home on the Tool's own page.
pub(super) fn picker(
    noun: &str,
    accept: &'static str,
    on_files: Callback<Vec<FileRef>>,
) -> Element {
    rsx! {
        Picker {
            label: format!("Choose another {noun}"),
            name: format!("{noun}-replace"),
            accept,
            on_files,
        }
    }
}

/// The two panes side by side from tablet width, and stacked below it.
pub(super) fn panes(panes: Panes) -> Element {
    let Panes {
        input,
        picker,
        output,
        output_footer,
        rail,
    } = panes;
    rsx! {
        div { class: "flex grow flex-col gap-4 tablet:min-h-0 tablet:flex-row",
            div {
                class: if rail { "flex shrink-0 flex-col gap-2 tablet:min-h-0 tablet:w-72" } else { "flex min-w-0 flex-col gap-2 tablet:min-h-0 tablet:flex-1" },
                "data-slot": "tool-input",
                div { class: "flex grow flex-col gap-2 tablet:min-h-0", {input} }
                div { class: "shrink-0", {picker} }
            }
            div {
                class: "flex min-w-0 flex-col gap-2 tablet:min-h-0 tablet:flex-1",
                "data-slot": "tool-output",
                div { class: "flex grow flex-col tablet:min-h-0", {output} }
                if let Some(footer) = output_footer {
                    div { class: "shrink-0", {footer} }
                }
            }
        }
    }
}

/// The blocks, each with Copy in its label, or the placeholder while there
/// are none. There is no download: a `text` output takes nothing away but by
/// Copy.
fn text_blocks(blocks: &[TextBlock], placeholder: &str) -> Element {
    rsx! {
        div {
            class: "flex grow flex-col gap-4 overflow-y-auto tablet:min-h-0",
            "aria-live": "polite",
            "data-has-value": (!blocks.is_empty()).then_some(""),
            if blocks.is_empty() {
                p {
                    class: "flex grow items-center justify-center p-4 text-center text-body-sm text-gray-500",
                    "data-slot": "output-placeholder",
                    "{placeholder}"
                }
            }
            for block in blocks {
                {text_block(block)}
            }
        }
    }
}

/// One block: the label with its details and Copy, then the value.
pub(in crate::shells::file_processor) fn text_block(block: &TextBlock) -> Element {
    let TextBlock {
        label,
        details,
        value,
    } = block;
    rsx! {
        div { key: "{label}", class: "flex max-h-72 shrink-0 flex-col",
            fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
                div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                    span { "{label}" }
                    if let Some(details) = details {
                        span { class: "text-body-xs text-gray-500", "· {details}" }
                    }
                    CopyButton { label: label.to_owned(), value: value.clone() }
                }
                pre {
                    class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                    "data-has-value": (!value.is_empty()).then_some(""),
                    "{value}"
                }
            }
        }
    }
}
