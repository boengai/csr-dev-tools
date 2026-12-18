//! The markup-to-PDF kit, `main`'s `MarkupToPdfShell` (`CONTEXT.md` → "Markup
//! to PDF shell"): "paste source markup, see the PDF Typst makes of it and
//! download it", which HTML to PDF and Markdown to PDF are made of.
//!
//! The kit is the whole Tool. A Tool names itself, its field's words, its saved
//! key and the one thing that differs, how its source becomes Markdown, and
//! returns [`ToolView::markup_to_pdf`] from its entry.
//!
//! - The source is saved as it is typed, and cleared when the dialog is closed.
//!   A source restored from before is compiled at once.
//! - The source is compiled 300 ms after it stops changing, in the Typst worker,
//!   one worker for the Tool. A source that has changed since is never shown: a
//!   compile of it that has started is ended, with its worker. A worker that
//!   is still loading is left to load, so that typing does not keep restarting
//!   a download of megabytes, and no source is sent to it until it has: the
//!   source that is latest then is the one compiled first, and the ones it
//!   replaced meanwhile are dropped (#929). A compile has 60 s.
//! - A blank source, or one that becomes blank Markdown, has no PDF and starts
//!   no worker. One over 262,144 characters is refused without a call, in words
//!   that say so (#905).
//! - Each page's SVG goes through the `DOMPurify` bridge and is written into a
//!   shadow root of its own, in the page's own document, so its links work
//!   (ADR-0034, the amendment of 2026-11-29). The PDF is shown as soon as it is
//!   read, and Download is armed with it, and each page as it is sanitised, in
//!   order (#923). A page the last
//!   compile also made is not sanitised or written again.
//! - The preview and Download are two views of one compile. An error of the
//!   compile hides both, so no one downloads what the source no longer makes, and
//!   says why in the status slot. A page that cannot be sanitised hides the
//!   preview alone: the PDF is the source's.

mod compiler;
mod document;
mod pipeline;
mod preview;
mod reply;
mod source;
#[cfg(test)]
mod tests;
mod view;

use dioxus::prelude::*;
use registry::{StorageKey, ToolKey};

pub use self::source::ToMarkdown;
use self::view::Converter;
use crate::entry::{Custom, ToolView};

/// What one markup-to-PDF Tool is.
#[derive(Clone, Copy)]
pub struct MarkupToPdfProps {
    /// The dialog's title and the tile's description are the registry's.
    pub tool: ToolKey,
    /// Where the source is saved.
    pub storage_key: StorageKey,
    /// The source field's label: `HTML Input`.
    pub source_label: &'static str,
    /// The editor's `data-testid` suffix: `html-to-pdf-source`.
    pub source_name: &'static str,
    /// What the empty editor says.
    pub placeholder: &'static str,
    /// Goes in the download's name: `csr-dev-tools_<slug>_<time>.pdf`.
    pub filename_slug: &'static str,
    /// The source as the Markdown the worker compiles.
    pub to_markdown: ToMarkdown,
}

/// One Tool has one set of these, so the Tool says whether they are the same:
/// two function pointers cannot be told apart reliably.
impl PartialEq for MarkupToPdfProps {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool
    }
}

impl ToolView<Custom> {
    /// The view of a Tool made of the markup-to-PDF kit: its tile with the
    /// `Convert` button, its dialog and its page.
    ///
    /// ```
    /// use registry::{StorageKey, ToolKey};
    /// use ui::entry::{Custom, ToolView};
    /// use ui::kits::markup_to_pdf::MarkupToPdfProps;
    ///
    /// fn entry(storage_key: StorageKey) -> ToolView<Custom> {
    ///     ToolView::markup_to_pdf(MarkupToPdfProps {
    ///         tool: ToolKey::MarkdownToPdf,
    ///         storage_key,
    ///         source_label: "Markdown Input",
    ///         source_name: "markdown-to-pdf-source",
    ///         placeholder: "# Document Title\n\nWrite **markdown** here...",
    ///         filename_slug: "markdown",
    ///         to_markdown: |markdown| Ok(markdown.to_owned()),
    ///     })
    /// }
    /// ```
    pub fn markup_to_pdf(tool: MarkupToPdfProps) -> Self {
        Self::new(rsx! {
            Converter { tool }
        })
    }
}
