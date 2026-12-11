//! A tab's run, as `main`'s `useAsyncAction` holds it: whether the worker is
//! being waited for, and what the last run came to. The latest run wins, and a
//! run that was left behind is dropped with the tab, whose scope it is spawned
//! in.

use std::future::Future;

use dioxus::prelude::*;

use crate::worker::Failure;

pub(crate) struct Job<T: 'static> {
    pub(crate) pending: Signal<bool>,
    pub(crate) result: Signal<Option<T>>,
    /// Counts the runs, so that an answer for one that is not the latest is
    /// dropped.
    latest: Signal<u64>,
}

impl<T: 'static> Clone for Job<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Job<T> {}

pub(crate) fn use_job<T: 'static>() -> Job<T> {
    Job {
        pending: use_signal(|| false),
        result: use_signal(|| None),
        latest: use_signal(|| 0),
    }
}

impl<T: 'static> Job<T> {
    /// Hides the last result, as `main`'s `reset`.
    pub(crate) fn reset(mut self) {
        self.result.set(None);
    }

    /// Takes `value` for `field`, which the last result was made with, and
    /// hides the result if that is a different value: it was made at the old
    /// one, as for a new password. The same value changes nothing (#858).
    pub(crate) fn change(self, mut field: Signal<String>, value: String) {
        if *field.peek() == value {
            return;
        }
        field.set(value);
        self.reset();
    }

    /// Starts `work`, which hides the last result and is pending until it has
    /// an answer. A cancelled run has no answer to show and nothing to say; a
    /// run that failed is told to `on_failure`.
    pub(crate) fn start(
        mut self,
        work: impl Future<Output = Result<T, Failure>> + 'static,
        on_failure: impl FnOnce() + 'static,
    ) {
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        self.pending.set(true);
        self.result.set(None);
        spawn(async move {
            let outcome = work.await;
            if *self.latest.peek() != ticket {
                return;
            }
            self.pending.set(false);
            match outcome {
                Ok(done) => self.result.set(Some(done)),
                Err(Failure::Cancelled) => {}
                Err(Failure::Failed) => on_failure(),
            }
        });
    }
}
