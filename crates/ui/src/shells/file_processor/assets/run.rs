//! The pipeline of the `assets` output (`main`'s `DerivedFileProcessor` with its
//! `useBatchAssetPipeline`): the image, decoded once when it is added, the
//! controls, and the files the Tool made of them. A run goes when the file is
//! added and on each change to the controls, or only when the Process button
//! is pressed; a result for an input that a newer one has overtaken is dropped.

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::limits::{DEFAULT_ERROR, within};
use super::made::Made;
use super::output::AssetsOutput;
use super::progress::Progress;
use super::{AssetsProps, Controls, ProcessAssets};
use crate::shells::file_processor::file::context::provide_controls;
use crate::shells::file_processor::intake::{Decoding, Intake, MAX_FILE_BYTES, use_intake};
use crate::shells::file_processor::props::Source;
use crate::shells::generator::Edit;
use crate::shells::runs::Runs;

/// What the pipeline has to show.
pub(super) struct Shown {
    pub(super) made: Option<Rc<Made>>,
    pub(super) error: Option<String>,
    pub(super) pending: bool,
    /// How far the run awaited has got, once its Tool has said.
    pub(super) progress: Option<(usize, usize)>,
}

impl Shown {
    /// What the status slot says: the Tool's `label` if it has one, else the
    /// reason of the run, else `main`'s fallback.
    pub(super) fn error(&self, label: Option<&'static str>) -> Option<String> {
        let reason = self.error.as_ref()?;
        Some(label.map_or_else(
            || {
                if reason.is_empty() {
                    DEFAULT_ERROR.to_owned()
                } else {
                    reason.clone()
                }
            },
            str::to_owned,
        ))
    }
}

/// The image added, the controls, and what the Tool made of them.
pub(super) struct AssetsRun<C: 'static> {
    intake: Intake,
    controls: Signal<C>,
    initial: Signal<C>,
    made: Signal<Option<Rc<Made>>>,
    error: Signal<Option<String>>,
    pending: Signal<bool>,
    progress: Signal<Option<(usize, usize)>>,
    runs: Runs,
    process: ProcessAssets<C>,
    /// A control change waits for the Process button.
    manual: bool,
}

impl<C: 'static> Clone for AssetsRun<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: 'static> Copy for AssetsRun<C> {}

/// A Tool's pipeline. It starts with no image and its initial controls, and
/// provides them to the components under it (`use_file_controls`).
pub(super) fn use_assets_run<C: Controls>(tool: &AssetsProps<C>) -> AssetsRun<C> {
    let intake = use_intake(
        tool.validate.unwrap_or(tool.accept),
        tool.reject_label,
        Decoding::Held,
    )
    .limited(MAX_FILE_BYTES);
    let run = AssetsRun {
        intake,
        controls: use_signal(|| tool.initial.clone()),
        initial: use_signal(|| tool.initial.clone()),
        made: use_signal(|| None),
        error: use_signal(|| None),
        pending: use_signal(|| false),
        progress: use_signal(|| None),
        runs: Runs::new(),
        process: tool.process,
        manual: tool.action_label.is_some(),
    };
    provide_controls(run.controls, move |edit| run.edit(edit));
    run
}

impl<C: Controls> AssetsRun<C> {
    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.intake.source()
    }

    pub(super) fn controls(&self) -> C {
        self.controls.cloned()
    }

    pub(super) fn shown(&self) -> Shown {
        let (pending, progress) = (*self.pending.read(), *self.progress.read());
        let (made, error) = (self.made.cloned(), self.error.cloned());
        Shown {
            made,
            error,
            pending,
            progress,
        }
    }

    /// Takes the first of the files picked or dropped, `main`'s `handleFiles`.
    pub(super) fn add(&mut self, files: &[FileRef]) {
        let mut run = *self;
        self.intake.add(files, move |source| run.show(source));
    }

    /// Whether a file of this name, type and size is one to read, and its ticket
    /// if so: see [`Intake::ask`].
    #[cfg(test)]
    pub(super) fn ask(&mut self, name: &str, mime_type: &str, size: u64) -> Option<u64> {
        self.intake.ask(name, mime_type, size)
    }

    /// An image has been read, or could not be: see [`Intake::arrived`].
    #[cfg(test)]
    pub(super) fn arrived(&mut self, ticket: u64, read: Option<Source>) {
        let mut run = *self;
        self.intake
            .arrived(ticket, read, move |source| run.show(source));
    }

    /// Makes the image the one shown. It keeps the controls and drops what the
    /// old one made, and runs the Tool unless a button waits to.
    pub(super) fn show(&mut self, source: Source) {
        self.clear();
        self.intake.set(Some(source));
        if !self.manual {
            self.launch();
        }
    }

    /// A change to the controls, applied to the ones in use now, and a run
    /// unless a button waits to.
    pub(super) fn edit(mut self, edit: Edit<C>) {
        edit(&mut self.controls.write());
        if !self.manual {
            self.launch();
        }
    }

    /// The Process button, or its key: a run, unless one is awaited or there is
    /// no file.
    pub(super) fn press(mut self) {
        if !*self.pending.peek() {
            self.launch();
        }
    }

    /// The dialog closing: back to the upload area with the initial controls,
    /// and the file still being read, or the run awaited, is dropped.
    pub(super) fn reset(&mut self) {
        self.intake.next_ticket();
        self.intake.set(None);
        self.controls.set(self.initial.cloned());
        self.clear();
    }

    /// Runs the Tool on the image with the controls, as `main`'s `regenerate`
    /// does: every earlier run is stale, and what is on show stays until the
    /// result arrives.
    fn launch(&mut self) {
        let Some(source) = self.intake.source() else {
            return;
        };
        let ticket = self.runs.next();
        self.pending.set(true);
        self.error.set(None);
        self.progress.set(None);
        let progress = Progress::new(self.progress, self.runs.latest, self.pending, ticket);
        let wait = (self.process)(source, self.controls.peek().clone(), progress);
        let run = *self;
        self.runs
            .show_later(wait, ticket, move |result| run.settle(result));
    }

    /// What a run came to: the files, or its reason and no files. A result past
    /// the limits is a reason too.
    fn settle(mut self, result: Result<AssetsOutput, String>) {
        match result.and_then(|output| within(&output).map(|()| output)) {
            Ok(output) => {
                self.made.set(Some(Rc::new(Made::new(output))));
                self.error.set(None);
            }
            Err(reason) => {
                self.made.set(None);
                self.error.set(Some(reason));
            }
        }
        self.pending.set(false);
        self.progress.set(None);
    }

    /// No result, no run: every run asked for is stale.
    fn clear(&mut self) {
        self.runs.next();
        self.made.set(None);
        self.error.set(None);
        self.pending.set(false);
        self.progress.set(None);
    }
}
