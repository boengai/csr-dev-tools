//! The File Processor pipeline as the shell uses it: the image added, and
//! what the Tool made of it. A file runs when it is added, since there are no
//! controls to change (`docs/ux/file-processor.md`).

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::intake::{Decoding, Intake, use_intake};
use super::props::{FileProcessorProps, Process, Source, TextBlock};

/// What the Tool made of the image, or why it made nothing.
pub(super) type Output = Result<Rc<[TextBlock]>, String>;

/// The image added, and what the Tool made of it.
#[derive(Clone, Copy)]
pub(super) struct Processor {
    intake: Intake,
    output: Signal<Option<Output>>,
    process: Process,
}

/// A Tool's pipeline. It starts with no image.
pub(super) fn use_processor(tool: &FileProcessorProps) -> Processor {
    Processor {
        intake: use_intake(tool.accept, tool.reject_label, Decoding::Required),
        output: use_signal(|| None),
        process: tool.process,
    }
}

impl Processor {
    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.intake.source()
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
        let mut processor = *self;
        self.intake.add(files, move |source| processor.show(source));
    }

    /// Whether a file of this name and type is one to read, and its ticket if
    /// so: see [`Intake::ask`].
    #[cfg(test)]
    pub(super) fn ask(&mut self, name: &str, mime_type: &str) -> Option<u64> {
        self.intake.ask(name, mime_type, 100)
    }

    /// An image has been read, or could not be: see [`Intake::arrived`].
    #[cfg(test)]
    pub(super) fn arrived(&mut self, ticket: u64, read: Option<Source>) {
        let mut processor = *self;
        self.intake
            .arrived(ticket, read, move |source| processor.show(source));
    }

    /// Makes the image the one shown, and runs the Tool on it.
    pub(super) fn show(&mut self, source: Source) {
        self.output.set(Some((self.process)(&source).map(Rc::from)));
        self.intake.set(Some(source));
    }

    /// The dialog closing: back to the upload area, and an image still being
    /// read is dropped.
    pub(super) fn reset(&mut self) {
        self.intake.next_ticket();
        self.intake.set(None);
        self.output.set(None);
    }
}
