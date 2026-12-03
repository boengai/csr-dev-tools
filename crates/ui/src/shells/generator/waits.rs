//! The `random` run that waits, `main`'s `run: { mode: 'random', slow: true }`:
//! RSA Key Generator's keys take the browser seconds. The Tool's `generate`
//! takes the options and gives a future; a run's output is shown when it
//! arrives, unless a newer run, or the dialog closing, came first, and the
//! output of the run before it is hidden until then.

use std::rc::Rc;

use dioxus::prelude::*;

use super::props::Making;
use super::run::{Output, Runner};
use crate::shells::runs::Runs;

/// The runs a Tool has started, and whether one is being awaited.
pub(super) struct Waits<O, T> {
    generate: fn(O) -> Making<T>,
    runs: Runs,
    busy: Signal<bool>,
}

impl<O, T> Waits<O, T> {
    /// The runs of `generate`, none started.
    pub(super) fn new(generate: fn(O) -> Making<T>) -> Self {
        Self {
            generate,
            runs: Runs::new(),
            busy: use_signal(|| false),
        }
    }
}

impl<O, T> Clone for Waits<O, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<O, T> Copy for Waits<O, T> {}

impl<O: Clone + 'static, T: 'static> Runner<O, T> for Waits<O, T> {
    /// Hides the output, and shows the new one when it arrives. The options
    /// are copied into the run, which outlives the call.
    fn start(self, options: &O, mut output: Signal<Output<T>>) {
        let ticket = self.runs.next();
        let mut busy = self.busy;
        output.set(None);
        busy.set(true);
        self.runs
            .show_later((self.generate)(options.clone()), ticket, move |made| {
                output.set(Some(made.map(Rc::new)));
                busy.set(false);
            });
    }

    /// Every run is stale, and the one awaited is dropped, with what it holds.
    fn stop(self) {
        let mut busy = self.busy;
        self.runs.next();
        busy.set(false);
    }

    fn busy(self) -> bool {
        *self.busy.read()
    }
}
