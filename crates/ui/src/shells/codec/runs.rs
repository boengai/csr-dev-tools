//! Running a Codec's source: now, or when the browser answers.

use std::rc::Rc;

use dioxus::prelude::*;

use super::mode::{Convertible, Mode, Run};
use super::run::Output;
use crate::shells::runs::Runs;
use crate::text::trim_js;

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
        Run::Waiting(wait) if F::WAITS => {
            runs.show_later(wait, ticket, move |result| output.set(result.map(Rc::from)));
        }
        Run::Waiting(_) => {}
    }
}
