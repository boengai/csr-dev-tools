//! The compile, `main`'s `useToolComputation` as `SortablePdfShell` runs it: the
//! Tool's `compute` makes the PDF of the cards, 150 ms after the last change to
//! them, and a result for an input that has changed since is never shown.

use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use super::bytes::{CompiledPdf, PdfBytes};

/// How long the input rests before the compile runs.
const DEBOUNCE: Duration = Duration::from_millis(150);

/// What a compile makes, `main`'s `BytesPdfResult`: the PDF and the names of
/// the files it left out of it. No bytes and no names is what no cards make.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Compiled {
    pub bytes: PdfBytes,
    /// Files the compile could not use, such as a PDF that needs a password.
    pub skipped: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Outcome {
    /// The last compile that went well: kept while a later one fails, so a Tool
    /// that hides it for the error (the layout does) shows it again when the
    /// next compile goes well.
    compiled: Compiled,
    error: Option<String>,
}

/// Where the compile stands. It is a handle to a signal, so it is `Copy`.
#[derive(Clone, Copy, PartialEq)]
pub struct Compile {
    outcome: Signal<Outcome>,
    /// Compares the input as it is with the one `bytes` were made of.
    out_of_date: Callback<(), bool>,
}

impl Compile {
    /// The PDF the cards make, for the download and the preview, and whether
    /// it is out of date: the cards, as they are in this render, are not what
    /// it was made of. That holds from the render of an edit until the compile
    /// of that edit, or of a newer one, lands. It is decided by comparing the
    /// input with the one the PDF came from, not by a flag the compile sets,
    /// which lags the edit by a frame and the 150 ms.
    pub fn bytes(&self) -> CompiledPdf {
        CompiledPdf::new(
            self.outcome.read().compiled.bytes.clone(),
            self.out_of_date.call(()),
        )
    }

    /// The files the compile left out.
    pub fn skipped(&self) -> Vec<String> {
        self.outcome.read().compiled.skipped.clone()
    }

    /// Why the last compile failed, until one goes well or the cards are gone.
    pub fn error(&self) -> Option<String> {
        self.outcome.read().error.clone()
    }
}

/// Runs `compute` on what `input` reads (the cards, and the Tool's controls):
///
/// - It runs 150 ms after the last change, and not before.
/// - A change drops the run that is going on, and its result with it.
/// - Nothing runs for an input that `is_empty`: the result and the error are
///   cleared at once.
/// - An `Err` is the error, and the last good result stays under it. Its
///   message goes in the status slot, and not in a toast.
/// - Each result is kept with the input it was made of, and
///   [`Compile::bytes`] says it is out of date when the input, as it is in
///   that render, is another. It does not wait for the 150 ms, or for the
///   effect that starts the run: a flag set by either lags the edit.
///
/// `input` is read in a reactive context, so each signal it reads is a thing
/// that makes a change, and it is compared by `==`, so two inputs that are
/// equal are the same one. Leaving the Tool ends a run that is going on.
pub fn use_pdf_compile<I, F>(
    input: impl Fn() -> I + 'static,
    is_empty: impl Fn(&I) -> bool + 'static,
    compute: impl Fn(I) -> F + 'static,
) -> Compile
where
    I: Clone + PartialEq + 'static,
    F: Future<Output = Result<Compiled, String>> + 'static,
{
    let mut outcome = use_signal(Outcome::default);
    // The input the last good result was made of: `None` while there is none.
    let mut made_of = use_signal(|| None::<I>);
    let input = Rc::new(input);
    let now = Rc::clone(&input);
    let out_of_date = use_callback(move |()| {
        let now = now();
        made_of
            .read()
            .as_ref()
            .is_some_and(|made_of| *made_of != now)
    });
    // The input that has rested, and the run waiting to hand it over.
    let mut rested = use_signal(|| None::<I>);
    let mut waiting = use_signal(|| None::<Timeout>);
    use_effect(move || {
        let current = input();
        // Whatever was asked for before is stale now: the run in progress ends.
        rested.set(None);
        if is_empty(&current) {
            waiting.set(None);
            outcome.set(Outcome::default());
            made_of.set(None);
            return;
        }
        let later = current.clone();
        match Timeout::start(DEBOUNCE, move || rested.set(Some(later))) {
            Ok(timeout) => waiting.set(Some(timeout)),
            // The host has no timers: it compiles at once.
            Err(_) => rested.set(Some(current)),
        }
    });
    // A new input cancels the run before it: its future is dropped.
    let _run = use_resource(move || {
        let source = rested();
        let run = source.clone().map(&compute);
        async move {
            if let Some(run) = run {
                match run.await {
                    Ok(compiled) => {
                        outcome.set(Outcome {
                            compiled,
                            error: None,
                        });
                        made_of.set(source);
                    }
                    Err(error) => outcome.with_mut(|outcome| outcome.error = Some(error)),
                }
            }
        }
    });
    Compile {
        outcome,
        out_of_date,
    }
}
