//! The live preview of one queued file under the controls, `main`'s
//! `useToolComputation` of `BatchFileProcessor`: the clicked file, else the first,
//! processed after the controls rest, and at once for another file. A result for
//! a file or controls that a newer one has overtaken is dropped.

use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use super::file::Item;
use super::load::load_source;
use super::made::Made;
use super::{Controls, ProcessItem};
use crate::shells::file_processor::props::Source;
use crate::shells::runs::Runs;

/// How long the controls rest before the preview is made again: `main`'s
/// `PREVIEW_DEBOUNCE_MS`.
pub(super) const DEBOUNCE: Duration = Duration::from_millis(250);

/// The file the preview is of: the one picked, else the first.
pub(super) fn target(items: &[Item], picked: Option<u64>) -> Option<&Item> {
    picked
        .and_then(|id| items.iter().find(|item| item.id == id))
        .or_else(|| items.first())
}

/// What the preview holds. Only one image is ever held: the file previewed,
/// decoded once for as many runs as the controls ask for.
#[derive(Clone, Copy)]
pub(super) struct Preview {
    /// The file the preview was last asked for, so that only another file runs
    /// at once.
    pub(super) last: Signal<Option<u64>>,
    source: Signal<Option<(u64, Rc<Source>)>>,
    pub(super) made: Signal<Option<Rc<Made>>>,
    pub(super) error: Signal<Option<String>>,
    pub(super) pending: Signal<bool>,
    /// The run the controls are resting for. Replacing or clearing it cancels it.
    waiting: Signal<Option<Timeout>>,
    runs: Runs,
}

impl Preview {
    pub(super) fn new() -> Self {
        Self {
            last: use_signal(|| None),
            source: use_signal(|| None),
            made: use_signal(|| None),
            error: use_signal(|| None),
            pending: use_signal(|| false),
            waiting: use_signal(|| None),
            runs: Runs::new(),
        }
    }

    /// Nothing to preview: every run is stale at once, and the image held and
    /// what was made of it go.
    pub(super) fn clear(mut self) {
        self.runs.next();
        self.waiting.set(None);
        self.source.set(None);
        self.made.set(None);
        self.error.set(None);
        self.pending.set(false);
    }

    /// Asks for a run after `delay`, or now: every earlier run is stale, and what
    /// is on show is of an earlier input. `start` is called with the run's ticket
    /// in the shell's runtime, since a timer's turn is outside it.
    pub(super) fn ask(mut self, delay: Option<Duration>, start: Callback<u64>) {
        let ticket = self.runs.next();
        self.pending.set(true);
        self.waiting.set(None);
        let resting =
            delay.and_then(|delay| Timeout::start(delay, move || start.call(ticket)).ok());
        if resting.is_some() {
            self.waiting.set(resting);
        } else {
            // No delay was asked for, or the host has no timers: it runs at once.
            start.call(ticket);
        }
    }

    /// Makes the preview of `item`, reading it only if it is not the file held.
    pub(super) fn begin<C: Controls>(
        self,
        ticket: u64,
        item: Item,
        controls: C,
        process: ProcessItem<C>,
    ) {
        let held = self
            .source
            .peek()
            .clone()
            .filter(|(id, _)| *id == item.id)
            .map(|(_, source)| source);
        let wait = async move {
            let source = match held {
                Some(source) => source,
                None => load_source(&item).await?,
            };
            let made = process(Rc::clone(&source), controls).await?;
            Ok::<_, String>((item.id, source, made))
        };
        self.runs
            .show_later(wait, ticket, move |result| self.settle(result));
    }

    /// What a run came to: the file, or its reason and no file.
    fn settle(mut self, result: Result<(u64, Rc<Source>, super::BatchOutput), String>) {
        match result {
            Ok((id, source, output)) => {
                self.source.set(Some((id, source)));
                self.made
                    .set(Some(Rc::new(Made::new(String::new(), output))));
                self.error.set(None);
            }
            Err(reason) => {
                self.made.set(None);
                self.error.set(Some(reason));
            }
        }
        self.pending.set(false);
    }
}
