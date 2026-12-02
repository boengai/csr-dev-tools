//! The File Processor pipeline as the shell uses it: the image added, and
//! what the Tool made of it. A file runs when it is added, since there are no
//! controls to change (`docs/ux/file-processor.md`).

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::file::FileRef;
use platform::object_url::ObjectUrl;

use super::accept;
use super::props::{FileProcessorProps, Process, Source, TextBlock};
use crate::primitives::toast;

/// What the Tool made of the image, or why it made nothing.
pub(super) type Output = Result<Rc<[TextBlock]>, String>;

/// The image added, and what the Tool made of it.
#[derive(Clone, Copy)]
pub(super) struct Processor {
    source: Signal<Option<Rc<Source>>>,
    output: Signal<Option<Output>>,
    /// Counts the files asked for, so that a file read after a newer one, or
    /// after the dialog closed, is dropped (`main`'s `useStaleSafeAsync`).
    latest: Signal<u64>,
    process: Process,
    accept: &'static str,
    reject_label: &'static str,
}

/// A Tool's pipeline. It starts with no image.
pub(super) fn use_processor(tool: &FileProcessorProps) -> Processor {
    Processor {
        source: use_signal(|| None),
        output: use_signal(|| None),
        latest: use_signal(|| 0),
        process: tool.process,
        accept: tool.accept,
        reject_label: tool.reject_label,
    }
}

impl Processor {
    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.source.cloned()
    }

    /// `None` until an image is added and after the dialog closes.
    pub(super) fn output(&self) -> Option<Output> {
        self.output.cloned()
    }

    /// What to draw: the blocks, and the Tool's reason for making none. Blocks
    /// beside a reason would read as valid, so a reason leaves none.
    pub(super) fn shown(&self) -> (Rc<[TextBlock]>, Option<String>) {
        match self.output() {
            Some(Ok(blocks)) => (blocks, None),
            Some(Err(error)) => (Rc::default(), Some(error)),
            None => (Rc::default(), None),
        }
    }

    /// Takes the first of the files picked or dropped, `main`'s `handleFiles`.
    pub(super) fn add(&mut self, files: &[FileRef]) {
        let Some(file) = files.first() else { return };
        let mime_type = file.mime_type();
        let Some(ticket) = self.ask(&file.name(), &mime_type) else {
            return;
        };
        let (mut processor, file) = (*self, file.clone());
        // From the shell's own scope, so it outlives the upload area that
        // is replaced by the work area when the image arrives.
        spawn(async move {
            let read = read(&file, mime_type, || processor.is_latest(ticket)).await;
            processor.arrived(ticket, read);
        });
    }

    /// Whether a file of this name and type is one to read, and its ticket if
    /// so. One the Tool does not `accept` is a toast, because reading a file is
    /// an action, and leaves what is shown as it was.
    pub(super) fn ask(&mut self, name: &str, mime_type: &str) -> Option<u64> {
        if accept::matches(self.accept, name, mime_type) {
            Some(self.next_ticket())
        } else {
            toast::error(self.reject_label);
            None
        }
    }

    /// An image has been read, or could not be. One that is not the latest
    /// asked for is dropped, and a preview URL with it.
    pub(super) fn arrived(&mut self, ticket: u64, read: Option<Source>) {
        if !self.is_latest(ticket) {
            return;
        }
        match read {
            Some(source) => self.show(source),
            // Reading the file failed, as `main`'s decode does: a toast, and
            // the upload area stays.
            None => toast::error(self.reject_label),
        }
    }

    /// Makes the image the one shown, and runs the Tool on it.
    pub(super) fn show(&mut self, source: Source) {
        self.output.set(Some((self.process)(&source).map(Rc::from)));
        self.source.set(Some(Rc::new(source)));
    }

    /// The dialog closing: back to the upload area, and an image still being
    /// read is dropped.
    pub(super) fn reset(&mut self) {
        self.next_ticket();
        self.source.set(None);
        self.output.set(None);
    }

    /// Whether no file has been asked for since this one.
    fn is_latest(&self, ticket: u64) -> bool {
        *self.latest.peek() == ticket
    }

    /// Asks for the next file, which makes every earlier one stale.
    pub(super) fn next_ticket(&mut self) -> u64 {
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        ticket
    }
}

/// Reads the file and decodes it, for its size and to know that the browser can
/// show it. `None` when it cannot be read or is not an image, and when `wanted`
/// says, after each wait, that a newer file has made this one stale: the work
/// that is left is not done.
async fn read(file: &FileRef, mime_type: String, wanted: impl Fn() -> bool) -> Option<Source> {
    let bytes = file
        .read()
        .await
        .inspect_err(|error| warn!("a file could not be read: {error}"))
        .ok()?;
    if !wanted() {
        return None;
    }
    let image = platform::image::decode(&bytes, &mime_type)
        .await
        .inspect_err(|error| warn!("an image could not be decoded: {error}"))
        .ok()?;
    if !wanted() {
        return None;
    }
    let url = ObjectUrl::new(&bytes, &mime_type)
        .inspect_err(|error| warn!("an image has no preview URL: {error}"))
        .ok();
    Some(Source::new(
        file.name(),
        file.size(),
        mime_type,
        Rc::from(bytes),
        (image.width(), image.height()),
        url,
    ))
}
