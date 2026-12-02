//! The runs of a Codec whose conversion waits: which is the latest, so that a
//! result for an earlier one is dropped, and the one being awaited.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::mode::Waiting;
use super::run::Output;

/// The runs of a conversion that waits, and what makes one stale (`main`'s
/// `useStaleSafeAsync`, as the file-processor shell's ticket).
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Runs {
    /// Counts the runs and the things that make a run stale, so that a result
    /// that arrives after one of them is dropped.
    pub(super) latest: Signal<u64>,
    /// The run being awaited. Dropping it drops the conversion's future, and
    /// the copies of the source and the password the future holds, as soon as
    /// the run is stale and not when the browser answers.
    awaited: Signal<Option<Task>>,
}

impl Runs {
    pub(super) fn new() -> Self {
        Self {
            latest: use_signal(|| 0),
            awaited: use_signal(|| None),
        }
    }

    /// Every run asked for so far is stale: a result that arrives for one is
    /// dropped, and the one awaited is cancelled. The ticket of the next.
    pub(super) fn next(mut self) -> u64 {
        if let Some(task) = self.awaited.take() {
            task.cancel();
        }
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        ticket
    }

    /// Shows `ticket`'s result when it arrives, unless a newer run, or what
    /// makes a run stale, has been asked for since. It is spawned from the
    /// shell's own scope, so it ends, and its work with it, when the Tool
    /// closes.
    pub(super) fn show_later(mut self, wait: Waiting, ticket: u64, mut output: Signal<Output>) {
        let latest = self.latest;
        let task = spawn(async move {
            let result = wait.await;
            if *latest.peek() == ticket {
                output.set(result.map(Rc::from));
            }
        });
        self.awaited.set(Some(task));
    }
}
