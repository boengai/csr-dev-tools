//! The batch pipeline and what it draws, proven with a stand-in Tool and
//! stand-in files: no browser reads or decodes anything here, so a test says
//! when each file's bytes and each run arrive.

mod files;
mod hostile;
mod preview;
mod runs;
mod saved;
mod shell;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use platform::file::FileRef;

use self::files::{Gate, arrive, gated, huge, png, reads, text_file, unreadable};

use super::file::Candidate;
use super::made::Made;
use super::state::{BatchRun, use_batch_run};
use super::{ActionIcon, BatchOutput, BatchProps, Noun, work};
use crate::primitives::toast::Toaster;
use crate::shells::file_processor::props::Source;
use crate::shells::file_processor::tests::page::Page;
use crate::shells::generator::{Edit, Making};

/// The controls of the stand-in Tool: a quality. 0 is not complete.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Quality(pub(super) u32);

type Answer = Result<BatchOutput, String>;

/// A run of the stand-in Tool: what it waits for, the file it was given and the
/// quality.
type Run = (Rc<Gate<Answer>>, String, u32);

thread_local! {
    /// The runs the Tool has started, in order.
    static RUNS: RefCell<Vec<Run>> = const { RefCell::new(Vec::new()) };
    /// The archives asked for: each entry's name and size.
    static ZIPPED: RefCell<Vec<Vec<(String, usize)>>> = const { RefCell::new(Vec::new()) };
    static ZIP_FAILS: Cell<bool> = const { Cell::new(false) };
    /// What the page has drawn so far, from the first render on.
    static PAGE: RefCell<Page> = RefCell::new(Page::default());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the shell's `ProcessItem` hands the image over by value, since a run outlives the call"
)]
fn make(source: Rc<Source>, Quality(quality): Quality) -> Making<BatchOutput> {
    let gate = Gate::new();
    RUNS.with(|runs| {
        runs.borrow_mut()
            .push((Rc::clone(&gate), source.name().to_owned(), quality));
    });
    Box::pin(gate.wait())
}

/// Tells the `run`th run what it came to.
pub(super) fn answer(run: usize, made: Answer) {
    let gate = RUNS.with(|runs| Rc::clone(&runs.borrow()[run].0));
    gate.open(made);
}

/// The file and quality each run was given.
pub(super) fn runs() -> Vec<(String, u32)> {
    RUNS.with(|runs| {
        runs.borrow()
            .iter()
            .map(|(_, name, quality)| (name.clone(), *quality))
            .collect()
    })
}

pub(super) fn webp(len: usize) -> BatchOutput {
    BatchOutput {
        mime_type: "image/webp".to_owned(),
        bytes: vec![7; len],
        width: 8,
        height: 4,
    }
}

pub(super) fn zipped() -> Vec<Vec<(String, usize)>> {
    ZIPPED.with(|zipped| zipped.borrow().clone())
}

fn draw_controls(quality: &Quality, _: Callback<Edit<Quality>>) -> Element {
    rsx! {
        p { "Quality ({quality.0})" }
    }
}

fn output_name(source: &Source, _: &Quality) -> String {
    source.name().replace(".png", ".webp")
}

fn ready(quality: &Quality) -> bool {
    quality.0 > 0
}

fn zip(entries: &[(&str, &[u8])], _: i64) -> Result<Vec<u8>, String> {
    ZIPPED.with(|zipped| {
        zipped.borrow_mut().push(
            entries
                .iter()
                .map(|(name, bytes)| ((*name).to_owned(), bytes.len()))
                .collect(),
        );
    });
    if ZIP_FAILS.with(Cell::get) {
        Err("no room".to_owned())
    } else {
        Ok(vec![b'z'])
    }
}

pub(super) fn tool() -> BatchProps<Quality> {
    BatchProps {
        title: "Squeeze".to_owned(),
        description: None,
        trigger_label: "Squeeze Images",
        upload_label: "Select images",
        noun: Noun {
            one: "image",
            other: "images",
        },
        accept: "image/png",
        reject_label: "Skipped files that are not images",
        failure_label: "Squeezing failed",
        action_label: "Squeeze",
        action_icon: ActionIcon::Image,
        result_label: "Squeezed",
        zip_prefix: "squeezed",
        initial: Quality(80),
        controls: draw_controls,
        ready,
        process: make,
        output_name,
        zip,
    }
}

/// Where the test component leaves its `BatchRun`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<BatchRun<Quality>>>>);

fn app() -> Element {
    let tool = tool();
    let run = use_batch_run(&tool);
    use_context::<Kept>().0.set(Some(run));
    let add = use_callback(move |files: Vec<FileRef>| run.add(&files));
    rsx! {
        Toaster {}
        {work(&tool, run, add)}
    }
}

/// The batch in a mounted component, with the stand-in Tool and files forgotten.
pub(super) fn mount() -> (VirtualDom, BatchRun<Quality>) {
    RUNS.with(|runs| runs.borrow_mut().clear());
    files::forget();
    ZIPPED.with(|zipped| zipped.borrow_mut().clear());
    ZIP_FAILS.with(|fails| fails.set(false));
    let kept = Kept::default();
    PAGE.with(|page| *page.borrow_mut() = Page::default());
    let mut vdom = VirtualDom::new(app).with_root_context(kept.clone());
    PAGE.with(|page| vdom.rebuild(&mut *page.borrow_mut()));
    let run = kept.0.get().unwrap();
    (vdom, run)
}

/// Adds the files to the queue and lets what they start run.
pub(super) fn add(vdom: &mut VirtualDom, run: BatchRun<Quality>, files: Vec<Candidate>) {
    vdom.in_scope(ScopeId::APP, || run.add_candidates(files));
    settle(vdom);
}

/// The names of the files in the queue.
pub(super) fn queued(vdom: &VirtualDom, run: BatchRun<Quality>) -> Vec<String> {
    vdom.in_scope(ScopeId::APP, || {
        run.items().iter().map(|item| item.name.clone()).collect()
    })
}

/// Renders what is left to render, into the page, and lets the work that waits
/// for the browser take a few turns: the host has no browser to wait on.
pub(super) fn settle(vdom: &mut VirtualDom) {
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..4 {
        PAGE.with(|page| vdom.render_immediate(&mut *page.borrow_mut()));
        // Pending when it has nothing left to do, which is as good as ready here.
        match std::pin::pin!(vdom.wait_for_work()).poll(&mut context) {
            Poll::Ready(()) | Poll::Pending => {}
        }
    }
}

/// Every text the page has drawn.
pub(super) fn texts() -> Vec<String> {
    PAGE.with(|page| page.borrow().texts.clone())
}

/// The values the page has set `name` to.
pub(super) fn attribute(name: &str) -> Vec<String> {
    PAGE.with(|page| page.borrow().attribute(name))
}

/// The file the preview of this run holds, if it made one.
pub(super) fn previewed(vdom: &VirtualDom, run: BatchRun<Quality>) -> Option<usize> {
    vdom.in_scope(ScopeId::APP, || {
        run.s()
            .preview
            .made
            .cloned()
            .map(|made: Rc<Made>| made.output().bytes.len())
    })
}
