//! The Tool computation pipeline of the file mode (`main`'s `useToolComputation`
//! in `SingleFileProcessor`): the image, the controls, and the file the Tool
//! made. A run follows the controls after their debounce, and a result for an
//! input that a newer one has overtaken is dropped.

use std::rc::Rc;
use std::time::Duration;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::file::FileRef;
use platform::object_url::ObjectUrl;
use platform::timers::Timeout;

use super::{Controls, DownloadName, FileOutput, FileProps};
use crate::primitives::toast;
use crate::shells::file_processor::intake::{Decoding, Intake, use_intake};
use crate::shells::file_processor::props::Source;
use crate::shells::generator::Edit;
use crate::shells::runs::Runs;

/// A file the Tool made, and the URL the page shows it from. The URL is
/// revoked when the file is replaced or the dialog closes.
pub(super) struct Made {
    output: FileOutput,
    url: Option<ObjectUrl>,
}

impl Made {
    pub(super) fn new(output: FileOutput) -> Self {
        let url = ObjectUrl::new(&output.bytes, &output.mime_type)
            .inspect_err(|error| warn!("a result has no preview URL: {error}"))
            .ok();
        Self { output, url }
    }

    pub(super) fn output(&self) -> &FileOutput {
        &self.output
    }

    pub(super) fn url(&self) -> Option<&str> {
        self.url.as_ref().map(ObjectUrl::as_str)
    }
}

/// What the pipeline has to show.
pub(super) struct Shown {
    pub(super) made: Option<Rc<Made>>,
    pub(super) error: Option<String>,
    pub(super) pending: bool,
}

impl Shown {
    /// The file, none while there is a reason: a result beside an error would
    /// read as valid, so an error leaves none.
    pub(super) fn made(&self) -> Option<&Made> {
        self.made.as_deref()
    }

    pub(super) fn pending(&self) -> bool {
        self.pending
    }

    /// What the status slot says: the Tool's `label` if it has one, else the
    /// reason of the run.
    pub(super) fn error(&self, label: Option<&'static str>) -> Option<String> {
        self.error
            .as_ref()
            .map(|reason| label.map_or_else(|| reason.clone(), str::to_owned))
    }
}

/// The image added, the controls, and what the Tool made of them.
pub(super) struct FileRun<C: 'static> {
    intake: Intake,
    controls: Signal<C>,
    initial: Signal<C>,
    made: Signal<Option<Rc<Made>>>,
    error: Signal<Option<String>>,
    pending: Signal<bool>,
    runs: Runs,
    /// The run the controls are resting for. Replacing or clearing it cancels it.
    waiting: Signal<Option<Timeout>>,
    /// Runs the Tool for a ticket, in the shell's runtime, since a timer's turn
    /// is outside it.
    start: Callback<u64>,
    debounce: Option<Duration>,
}

impl<C: 'static> Clone for FileRun<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: 'static> Copy for FileRun<C> {}

/// A Tool's pipeline. It starts with no image and its initial controls, and
/// provides them to the components under it (`use_file_controls`).
pub(super) fn use_file_run<C: Controls>(tool: &FileProps<C>, limit: Option<u64>) -> FileRun<C> {
    let intake = use_intake(tool.accept, tool.reject_label, Decoding::Lenient);
    let intake = limit.map_or(intake, |bytes| intake.limited(bytes));
    let controls = use_signal(|| tool.initial.clone());
    let (made, error, pending) = (
        use_signal(|| None),
        use_signal(|| None),
        use_signal(|| false),
    );
    let runs = Runs::new();
    let process = tool.process;
    let start = use_callback(move |ticket: u64| {
        let Some(source) = intake.source() else {
            return;
        };
        let wait = process(source, controls.peek().clone());
        runs.show_later(wait, ticket, move |result| {
            settle(result, made, error, pending);
        });
    });
    let run = FileRun {
        intake,
        controls,
        initial: use_signal(|| tool.initial.clone()),
        made,
        error,
        pending,
        runs,
        waiting: use_signal(|| None),
        start,
        debounce: tool.debounce,
    };
    // The panes this pipeline feeds get its controls, so that no shell that
    // runs it can forget to hand them over.
    super::context::provide(&run);
    run
}

/// What a run came to: the file, or its reason and no file.
fn settle(
    result: Result<FileOutput, String>,
    mut made: Signal<Option<Rc<Made>>>,
    mut error: Signal<Option<String>>,
    mut pending: Signal<bool>,
) {
    match result {
        Ok(output) => {
            made.set(Some(Rc::new(Made::new(output))));
            error.set(None);
        }
        Err(reason) => {
            made.set(None);
            error.set(Some(reason));
        }
    }
    pending.set(false);
}

impl<C: Controls> FileRun<C> {
    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.intake.source()
    }

    pub(super) fn controls_signal(&self) -> Signal<C> {
        self.controls
    }

    pub(super) fn controls(&self) -> C {
        self.controls.cloned()
    }

    pub(super) fn shown(&self) -> Shown {
        Shown {
            made: self.made.cloned(),
            error: self.error.cloned(),
            pending: *self.pending.read(),
        }
    }

    /// Takes the first of the files picked or dropped, `main`'s `handleFiles`.
    pub(super) fn add(&mut self, files: &[FileRef]) {
        let mut run = *self;
        self.intake
            .add(files, move |source| run.start_from(Some(source)));
    }

    /// Whether a file of this name, type and size is one to read, and its ticket.
    #[cfg(test)]
    pub(super) fn ask(&mut self, name: &str, mime_type: &str, size: u64) -> Option<u64> {
        self.intake.ask(name, mime_type, size)
    }

    /// A new file starts from the initial controls and runs at once, as `main`'s
    /// `startFrom` does, so a Tool re-derives what it keeps from the new image.
    /// No file is the empty state.
    pub(super) fn start_from(&mut self, source: Option<Source>) {
        self.controls.set(self.initial.cloned());
        let has_file = source.is_some();
        self.intake.set(source);
        if has_file {
            self.enqueue(None);
        } else {
            self.clear();
        }
    }

    /// The dialog closing: back to the upload area, and the file still being
    /// read is dropped.
    pub(super) fn reset(&mut self) {
        self.intake.next_ticket();
        self.start_from(None);
    }

    /// A change to the controls, applied to the ones in use now, and a run
    /// after they rest.
    pub(super) fn edit(mut self, edit: Edit<C>) {
        edit(&mut self.controls.write());
        self.enqueue(self.debounce);
    }

    /// Saves the file under the name the Tool gives it.
    pub(super) fn download(&self, name: DownloadName<C>) {
        let (Some(made), Some(source)) = (self.made.peek().clone(), self.intake.source()) else {
            return;
        };
        let output = made.output();
        let filename = name(output, &source, &self.controls.peek());
        if let Err(error) =
            platform::download::save_bytes(&output.bytes, &output.mime_type, &filename)
        {
            warn!("{filename} could not be saved: {error}");
            toast::error(format!("Failed to download {filename}"));
        }
    }

    /// Asks for a run after `delay`: every earlier input, and the run awaited,
    /// are stale at once, and the file on show is of an earlier input.
    fn enqueue(&mut self, delay: Option<Duration>) {
        let ticket = self.runs.next();
        let start = self.start;
        self.pending.set(true);
        self.waiting.set(None);
        match delay.map(|delay| Timeout::start(delay, move || start.call(ticket))) {
            Some(Ok(timeout)) => self.waiting.set(Some(timeout)),
            // No delay was asked for, or the host has no timers: it runs at once.
            _ => start.call(ticket),
        }
    }

    /// No file: nothing runs, shown or waited for.
    fn clear(&mut self) {
        self.runs.next();
        self.waiting.set(None);
        self.made.set(None);
        self.error.set(None);
        self.pending.set(false);
    }
}
