//! The runs of a shell whose work waits for the browser: which is the latest,
//! so that a result for an earlier one is dropped, and the one being awaited.
//! The Codec shell's conversions use it, and so does the Generator shell's slow
//! run.

use std::future::Future;

use dioxus::core::Task;
use dioxus::prelude::*;

/// The runs of work that waits, and what makes one stale (`main`'s
/// `useStaleSafeAsync`, as the file-processor shell's ticket).
#[derive(Clone, Copy, PartialEq)]
pub(in crate::shells) struct Runs {
    /// Counts the runs and the things that make a run stale, so that a result
    /// that arrives after one of them is dropped.
    pub(in crate::shells) latest: Signal<u64>,
    /// The run being awaited. Dropping it drops the work's future, and the
    /// copies of the input the future holds, as soon as the run is stale and
    /// not when the browser answers.
    awaited: Signal<Option<Task>>,
}

impl Runs {
    pub(in crate::shells) fn new() -> Self {
        Self {
            latest: use_signal(|| 0),
            awaited: use_signal(|| None),
        }
    }

    /// Every run asked for so far is stale: a result that arrives for one is
    /// dropped, and the one awaited is cancelled. The ticket of the next.
    pub(in crate::shells) fn next(mut self) -> u64 {
        if let Some(task) = self.awaited.take() {
            task.cancel();
        }
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        ticket
    }

    /// Gives `finish` what `wait` comes to when it arrives, unless a newer run,
    /// or what makes a run stale, has been asked for since. It is spawned from
    /// the shell's own scope, so it ends, and its work with it, when the Tool
    /// closes.
    pub(in crate::shells) fn show_later<R: 'static>(
        mut self,
        wait: impl Future<Output = R> + 'static,
        ticket: u64,
        finish: impl FnOnce(R) + 'static,
    ) {
        let latest = self.latest;
        let task = spawn(async move {
            let result = wait.await;
            if *latest.peek() == ticket {
                finish(result);
            }
        });
        self.awaited.set(Some(task));
    }
}
