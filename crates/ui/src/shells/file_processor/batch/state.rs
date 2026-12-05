//! The batch pipeline's state, `main`'s `BatchFileProcessor` hooks: the queue,
//! the controls, the step the dialog is on, and the results.

use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::prelude::*;

use super::file::Item;
use super::load::UNREADABLE;
use super::made::Made;
use super::preview::{Preview, target};
use super::{BatchProps, Controls, Noun, OutputName, ProcessItem, Ready, ZipFiles, format};
use crate::shells::generator::Edit;
use crate::shells::runs::Runs;

/// Where the dialog is: choosing and previewing, running, or looking at what
/// was made, `main`'s `FileProcessorBatchStep`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Queue,
    Processing,
    Results,
}

/// What one file came to.
pub(super) enum Outcome {
    Done(Rc<Made>),
    Failed(String),
}

/// A file of a run and what it came to, `main`'s `FileProcessorResult`.
pub(super) struct Finished {
    pub(super) item: Item,
    pub(super) outcome: Outcome,
}

impl Finished {
    pub(super) fn made(&self) -> Option<&Rc<Made>> {
        match &self.outcome {
            Outcome::Done(made) => Some(made),
            Outcome::Failed(_) => None,
        }
    }
}

/// What the Tool hands the shell, for the parts of the pipeline that are not
/// signals.
pub(super) struct Hooks<C> {
    pub(super) process: ProcessItem<C>,
    pub(super) output_name: OutputName<C>,
    pub(super) ready: Ready<C>,
    pub(super) zip: ZipFiles,
    pub(super) accept: &'static str,
    pub(super) reject_label: &'static str,
    pub(super) failure_label: &'static str,
    pub(super) zip_prefix: &'static str,
}

impl<C> Clone for Hooks<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C> Copy for Hooks<C> {}

/// The files queued, the controls, the preview and the results: what the
/// pipeline is made of. It is too large to pass about, so [`BatchRun`] is the
/// handle to it.
pub(super) struct State<C: 'static> {
    pub(super) items: Signal<Vec<Item>>,
    pub(super) next_id: Signal<u64>,
    /// The ids of the files not yet scanned, in order.
    pub(super) unread: Signal<VecDeque<u64>>,
    pub(super) reading: Signal<bool>,
    /// The scan of the queue. Cancelling it drops the file being read.
    pub(super) scans: Runs,
    pub(super) step: Signal<Step>,
    pub(super) progress: Signal<(usize, usize)>,
    pub(super) results: Signal<Vec<Rc<Finished>>>,
    /// The file the preview is of, when it is not the first.
    pub(super) picked: Signal<Option<u64>>,
    /// The result compared with its original, when it is not the first.
    pub(super) picked_result: Signal<Option<u64>>,
    pub(super) controls: Signal<C>,
    pub(super) initial: Signal<C>,
    pub(super) runs: Runs,
    pub(super) preview: Preview,
    /// Makes the preview for a ticket, in the shell's runtime.
    pub(super) start: Callback<u64>,
    pub(super) hooks: Hooks<C>,
}

impl<C: 'static> Clone for State<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: 'static> Copy for State<C> {}

/// The pipeline of a Tool, as a handle that is cheap to copy into the handlers
/// of every row.
pub(super) struct BatchRun<C: 'static>(CopyValue<State<C>>);

impl<C: 'static> Clone for BatchRun<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: 'static> Copy for BatchRun<C> {}

/// A Tool's pipeline. It starts with no files and its initial controls.
pub(super) fn use_batch_run<C: Controls>(tool: &BatchProps<C>) -> BatchRun<C> {
    let state = new_state(tool);
    BatchRun(use_hook(|| CopyValue::new(state)))
}

fn new_state<C: Controls>(tool: &BatchProps<C>) -> State<C> {
    let items = use_signal(Vec::new);
    let picked = use_signal(|| None);
    let controls = use_signal(|| tool.initial.clone());
    let preview = Preview::new();
    let process = tool.process;
    let start = use_callback(move |ticket: u64| {
        let item = target(&items.peek(), *picked.peek()).cloned();
        if let Some(item) = item {
            preview.begin(ticket, item, controls.peek().clone(), process);
        }
    });
    State {
        items,
        next_id: use_signal(|| 0),
        unread: use_signal(VecDeque::new),
        reading: use_signal(|| false),
        scans: Runs::new(),
        step: use_signal(|| Step::Queue),
        progress: use_signal(|| (0, 0)),
        results: use_signal(Vec::new),
        picked,
        picked_result: use_signal(|| None),
        controls,
        initial: use_signal(|| tool.initial.clone()),
        runs: Runs::new(),
        preview,
        start,
        hooks: Hooks {
            process,
            output_name: tool.output_name,
            ready: tool.ready,
            zip: tool.zip,
            accept: tool.accept,
            reject_label: tool.reject_label,
            failure_label: tool.failure_label,
            zip_prefix: tool.zip_prefix,
        },
    }
}

impl<C: Controls> BatchRun<C> {
    /// The state, to read or to change: its signals are copies of the pipeline's.
    pub(super) fn s(self) -> State<C> {
        *self.0.read()
    }

    pub(super) fn items(self) -> Vec<Item> {
        self.s().items.cloned()
    }

    pub(super) fn step(self) -> Step {
        *self.s().step.read()
    }

    pub(super) fn controls(self) -> C {
        self.s().controls.cloned()
    }

    /// Whether the controls are complete enough to process.
    pub(super) fn ready(self) -> bool {
        let s = self.s();
        (s.hooks.ready)(&s.controls.read())
    }

    /// The id of the file the preview is of.
    pub(super) fn previewed(self) -> Option<u64> {
        let s = self.s();
        target(&s.items.read(), *s.picked.read()).map(|item| item.id)
    }

    /// Draws the Tool's settings, with the setter that runs the preview again.
    pub(super) fn draw_controls(self, draw: super::DrawControls<C>) -> Element {
        let edit = Callback::new(move |edit: Edit<C>| self.edit(edit));
        draw(&self.controls(), edit)
    }

    /// What the status slot says: why the preview failed, while there is one to
    /// make.
    pub(super) fn error(self) -> Option<String> {
        let s = self.s();
        let showing = self.step() == Step::Queue && self.ready() && !s.items.read().is_empty();
        let reason = s.preview.error.cloned().filter(|_| showing)?;
        let reason = if reason.is_empty() {
            UNREADABLE.to_owned()
        } else {
            reason
        };
        Some(format!("Preview failed: {reason}"))
    }

    /// What the status slot adds to a valid run: how many files are left out.
    pub(super) fn notices(self, noun: Noun) -> Vec<String> {
        let results = self.s().results;
        let failed = results.read().iter().filter(|r| r.made().is_none()).count();
        if self.step() != Step::Results || failed == 0 {
            return Vec::new();
        }
        let verb = if failed == 1 { "is" } else { "are" };
        vec![format!(
            "{} could not be processed and {verb} left out of the download.",
            format::count(failed, noun)
        )]
    }
}
