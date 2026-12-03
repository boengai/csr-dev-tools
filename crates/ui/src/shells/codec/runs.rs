//! The runs of a Codec whose conversion waits: which is the latest, so that a
//! result for an earlier one is dropped, and the one being awaited.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::mode::{Convertible, Mode, Run, Waiting};
use super::run::Output;
use crate::text::trim_js;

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

/// What a source runs to in `mode`, given the control's value. A blank one is
/// the empty state.
pub(super) fn run_of<F: Convertible>(
    mode: &Mode<F>,
    (source, control): (&str, &str),
    notices: Option<Signal<Vec<String>>>,
) -> Run {
    if trim_js(source).is_empty() {
        Run::Ready(Ok(String::new()))
    } else {
        mode.convert.run(source, control, notices)
    }
}

/// Runs the source of the open mode, and shows what it ran to, now or when it
/// arrives. It makes every earlier run stale.
pub(super) fn start<F: Convertible>(
    modes: &'static [Mode<F>],
    (mode, source, control): (Signal<usize>, Signal<String>, Signal<String>),
    runs: Runs,
    (mut output, notices): (Signal<Output>, Option<Signal<Vec<String>>>),
) {
    let ticket = runs.next();
    match run_of(
        &modes[*mode.peek()],
        (&source.peek(), &control.peek()),
        notices,
    ) {
        Run::Ready(result) => output.set(result.map(Rc::from)),
        Run::Waiting(wait) if F::WAITS => runs.show_later(wait, ticket, output),
        Run::Waiting(_) => {}
    }
}
