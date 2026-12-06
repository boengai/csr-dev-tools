//! The harness of the `assets` tests: a stand-in Tool whose runs arrive when a
//! test says so, stand-in files, and the page the shell draws.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use platform::file::FileRef;

use super::super::run::{AssetsRun, use_assets_run};
use super::super::view::work;
use super::super::{Asset, AssetGroup, AssetText, AssetsOutput, AssetsProps, Progress};
use crate::frame::presentation::ToolPresentation;
use crate::primitives::toast::Toaster;
use crate::shells::file_processor::props::{Source, TextBlock};
use crate::shells::file_processor::tests::page::Page;
use crate::shells::file_processor::use_file_controls;
use crate::shells::generator::{Edit, Making};

/// The controls of the stand-in Tool: a tint.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Tint(pub(super) &'static str);

pub(super) type Answer = Result<AssetsOutput, String>;

/// What a run of the stand-in Tool waits for, and who to tell when it comes.
#[derive(Default)]
struct Gate {
    answer: RefCell<Option<Answer>>,
    waker: RefCell<Option<Waker>>,
}

impl Gate {
    /// The run is told what it came to, and woken.
    fn open(&self, made: Answer) {
        *self.answer.borrow_mut() = Some(made);
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }
}

/// A run of the stand-in Tool: what it waits for, the file and tint it was
/// given, and how to say how far it has got.
struct Run {
    gate: Rc<Gate>,
    name: String,
    tint: &'static str,
    progress: Progress,
}

thread_local! {
    /// The runs the Tool has started, in order.
    static RUNS: RefCell<Vec<Run>> = const { RefCell::new(Vec::new()) };
    /// The archives asked for: each entry's path and size.
    static ZIPPED: RefCell<Vec<Vec<(String, usize)>>> = const { RefCell::new(Vec::new()) };
    pub(super) static ZIP_FAILS: Cell<bool> = const { Cell::new(false) };
    /// The Tool the mounted component runs.
    static TOOL: RefCell<Option<AssetsProps<Tint>>> = const { RefCell::new(None) };
    /// What the page has drawn so far, from the first render on.
    static PAGE: RefCell<Page> = RefCell::new(Page::default());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the shell's `ProcessAssets` hands the image over by value, since a run outlives the call"
)]
fn make(source: Rc<Source>, Tint(tint): Tint, progress: Progress) -> Making<AssetsOutput> {
    let gate = Rc::new(Gate::default());
    RUNS.with(|runs| {
        runs.borrow_mut().push(Run {
            gate: Rc::clone(&gate),
            name: source.name().to_owned(),
            tint,
            progress,
        });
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
pub(super) fn answer(run: usize, made: Answer) {
    RUNS.with(|runs| runs.borrow()[run].gate.open(made));
}

/// The `run`th run says it has done `current` of `total` steps.
pub(super) fn report(run: usize, current: usize, total: usize) {
    let progress = RUNS.with(|runs| runs.borrow()[run].progress);
    progress.report(current, total);
}

/// The file and tint each run was given.
pub(super) fn runs() -> Vec<(String, &'static str)> {
    RUNS.with(|runs| {
        runs.borrow()
            .iter()
            .map(|run| (run.name.clone(), run.tint))
            .collect()
    })
}

/// How many holders the `run`th run's gate has: its own, and the awaited
/// future's while that has not been dropped.
pub(super) fn holders(run: usize) -> usize {
    RUNS.with(|runs| Rc::strong_count(&runs.borrow()[run].gate))
}

pub(super) fn zipped() -> Vec<Vec<(String, usize)>> {
    ZIPPED.with(|zipped| zipped.borrow().clone())
}

pub(super) fn icon(name: &str, len: usize) -> Asset {
    Asset::new(
        name.to_owned(),
        "image/png".to_owned(),
        vec![7; len],
        "16x16".to_owned(),
    )
}

/// A result of one group of two files, and two texts, one of them zipped.
pub(super) fn made() -> AssetsOutput {
    AssetsOutput {
        groups: vec![AssetGroup {
            label: "Icons",
            assets: vec![
                icon("a.png", 10).with_zip_path("icons/a.png".to_owned()),
                icon("b.png", 20).with_details(vec!["maskable".to_owned()]),
            ],
        }],
        texts: vec![
            AssetText::new(TextBlock::new("Link tags", "<link />".to_owned())),
            AssetText::new(TextBlock::new("Manifest", "{}".to_owned()))
                .with_zip_path("manifest.json".to_owned()),
        ],
    }
}

fn draw_controls(tint: &Tint, _: Callback<Edit<Tint>>) -> Element {
    rsx! {
        p { "Tint: {tint.0}" }
    }
}

/// A pane that reads the controls as the Tool's own pane does (`use_file_controls`).
#[component]
fn Preview() -> Element {
    let tint = use_file_controls::<Tint>().get();
    rsx! {
        p { "Preview: {tint.0}" }
    }
}

fn draw_source(source: &Source) -> Element {
    rsx! {
        p { "Source: {source.name()}" }
        Preview {}
    }
}

pub(super) fn zip(entries: &[(&str, &[u8])], _: i64) -> Result<Vec<u8>, String> {
    ZIPPED.with(|zipped| {
        zipped.borrow_mut().push(
            entries
                .iter()
                .map(|(path, bytes)| ((*path).to_owned(), bytes.len()))
                .collect(),
        );
    });
    if ZIP_FAILS.with(Cell::get) {
        Err("no room".to_owned())
    } else {
        Ok(vec![b'z'])
    }
}

/// A Tool that runs when a file is added and on each change to its controls.
pub(super) fn tool() -> AssetsProps<Tint> {
    AssetsProps {
        title: "Icons".to_owned(),
        description: None,
        trigger_label: "Make Icons",
        upload_label: "Select image",
        noun: "image",
        accept: "image/png",
        validate: Some("image/*"),
        reject_label: "Not an image",
        error_label: None,
        pending_label: "Generating",
        placeholder: "Add an image to make its icons",
        action_label: None,
        zip_prefix: "icons",
        initial: Tint("red"),
        controls: Some(draw_controls),
        source: draw_source,
        process: make,
        zip,
    }
}

/// [`tool`], with a Process button.
pub(super) fn slow_tool() -> AssetsProps<Tint> {
    AssetsProps {
        action_label: Some("Generate"),
        ..tool()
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

/// Where the test component leaves its `AssetsRun`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<AssetsRun<Tint>>>>);

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool = TOOL.with(|tool| tool.borrow().clone()).unwrap_or_else(tool);
    let mut run = use_assets_run(&tool);
    use_context::<Kept>().0.set(Some(run));
    let add = use_callback(move |files: Vec<FileRef>| run.add(&files));
    let press = use_callback(move |()| run.press());
    rsx! {
        Toaster {}
        {work(&tool, &run, add, press)}
    }
}

/// The Tool's shell in a mounted component, with the stand-in Tool's runs
/// forgotten.
pub(super) fn mount() -> (VirtualDom, AssetsRun<Tint>) {
    mount_with(tool())
}

/// [`mount`] for another Tool.
pub(super) fn mount_with(tool: AssetsProps<Tint>) -> (VirtualDom, AssetsRun<Tint>) {
    RUNS.with(|runs| runs.borrow_mut().clear());
    ZIPPED.with(|zipped| zipped.borrow_mut().clear());
    ZIP_FAILS.with(|fails| fails.set(false));
    TOOL.with(|set| *set.borrow_mut() = Some(tool));
    let kept = Kept::default();
    PAGE.with(|page| *page.borrow_mut() = Page::default());
    let mut vdom = VirtualDom::new(app).with_root_context(kept.clone());
    PAGE.with(|page| vdom.rebuild(&mut *page.borrow_mut()));
    let run = kept.0.get().unwrap();
    (vdom, run)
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

/// What the run shows now: whether it has files, its reason and whether it is
/// awaited.
pub(super) fn shown(
    vdom: &VirtualDom,
    run: &AssetsRun<Tint>,
) -> (Option<usize>, Option<String>, bool) {
    vdom.in_scope(ScopeId::APP, || {
        let shown = run.shown();
        let files = shown
            .made
            .as_ref()
            .map(|made| made.groups().iter().map(|group| group.assets.len()).sum());
        (files, shown.error(None), shown.pending)
    })
}
