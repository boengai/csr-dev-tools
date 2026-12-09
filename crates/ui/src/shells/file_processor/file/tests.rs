//! The pipeline the file mode runs, and what it draws.

mod controls;
mod limit;
mod pipeline;
mod shell;

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use dioxus::prelude::*;

use super::run::{FileRun, use_file_run};
use super::{FileOutput, FileProps};
use crate::shells::file_processor::props::Source;
use crate::shells::generator::{Edit, Making};

/// The controls of the test Tool: a quality, as Image Compressor has.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Quality(pub(super) u32);

/// What a run of the test Tool waits for, and who to tell when it comes.
#[derive(Default)]
struct Gate {
    answer: RefCell<Option<Result<FileOutput, String>>>,
    waker: RefCell<Option<Waker>>,
}

/// A run of the test Tool: what it waits for, what it was given, and the quality.
type Run = (Rc<Gate>, Rc<Source>, u32);

thread_local! {
    /// The runs the Tool has started, in order, each with what it was given.
    static RUNS: RefCell<Vec<Run>> = const { RefCell::new(Vec::new()) };
    /// How often Download asked the Tool for a file name.
    static NAMED: Cell<u32> = const { Cell::new(0) };
}

/// A run that is ready when `answer` says so.
fn make(source: Rc<Source>, Quality(quality): Quality) -> Making<FileOutput> {
    let gate = Rc::new(Gate::default());
    RUNS.with(|runs| {
        runs.borrow_mut().push((Rc::clone(&gate), source, quality));
    });
    Box::pin(poll_fn(move |cx| {
        if let Some(made) = gate.answer.take() {
            return Poll::Ready(made);
        }
        *gate.waker.borrow_mut() = Some(cx.waker().clone());
        Poll::Pending
    }))
}

/// Tells the `run`th run what it came to.
pub(super) fn answer(run: usize, made: Result<FileOutput, String>) {
    let gate = RUNS.with(|runs| Rc::clone(&runs.borrow()[run].0));
    *gate.answer.borrow_mut() = Some(made);
    if let Some(waker) = gate.waker.take() {
        waker.wake();
    }
}

/// How often the Tool has run, and what each run was given.
pub(super) fn runs() -> Vec<(String, u32)> {
    RUNS.with(|runs| {
        runs.borrow()
            .iter()
            .map(|(_, source, quality)| (source.name().to_owned(), *quality))
            .collect()
    })
}

pub(super) fn jpeg(len: usize) -> FileOutput {
    FileOutput {
        mime_type: "image/jpeg".to_owned(),
        bytes: vec![7; len],
    }
}

fn draw_source(source: &Source) -> Element {
    rsx! {
        p { "Source: {source.name()}" }
    }
}

fn draw_controls(quality: &Quality, _: Callback<Edit<Quality>>) -> Element {
    rsx! {
        p { "Quality ({quality.0})" }
    }
}

fn draw_result(view: &super::ResultView<'_>) -> Element {
    let size = view.result.map_or(0, |file| file.bytes.len());
    let state = if view.pending { "pending" } else { "settled" };
    rsx! {
        p { "Result: {size} bytes, {state}" }
    }
}

fn download_name(file: &FileOutput, source: &Source, quality: &Quality) -> String {
    NAMED.with(|named| named.set(named.get() + 1));
    format!("{}-{}-{}", source.name(), file.bytes.len(), quality.0)
}

pub(super) fn tool() -> FileProps<Quality> {
    FileProps {
        title: "Squeeze".to_owned(),
        description: None,
        trigger_label: "Squeeze",
        upload_label: "Select image",
        noun: "image",
        accept: "image/png",
        reject_label: "Not a PNG",
        error_label: None,
        initial: Quality(80),
        debounce: Some(Duration::from_millis(300)),
        controls: draw_controls,
        source: draw_source,
        process: make,
        result: draw_result,
        download_name,
    }
}

/// A PNG of this name, 100 bytes.
pub(super) fn png(name: &str) -> Source {
    Source::new(
        name.to_owned(),
        100,
        "image/png".to_owned(),
        Rc::from(&b"x"[..]),
        (8, 4),
        None,
    )
}

/// Where the test component leaves its `FileRun`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<FileRun<Quality>>>>);

/// A `FileRun` in a mounted component, with the Tool's runs forgotten.
pub(super) fn mount() -> (VirtualDom, FileRun<Quality>) {
    RUNS.with(|runs| runs.borrow_mut().clear());
    NAMED.with(|named| named.set(0));
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let run = use_file_run(&tool(), None);
        use_context::<Kept>().0.set(Some(run));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let run = kept.0.get().unwrap();
    (vdom, run)
}
