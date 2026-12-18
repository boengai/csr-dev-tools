//! The compile, `main`'s `useToolComputation` as `MarkupToPdfShell` runs it, over
//! a worker that can be stopped: one call at a time, 300 ms after the source
//! stops changing, and only the latest source's answer is shown. A source that
//! is replaced while the worker loads is never sent to it (#929).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;
use platform::worker::WorkerError;

use super::compiler::Compiler;
use super::document::{Document, Reading, read};
use super::source::{ToMarkdown, is_blank, markdown_of};

/// How long the source rests before it is compiled.
const DEBOUNCE: Duration = Duration::from_millis(300);

/// What the last compile that finished came to.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Outcome {
    /// Kept while a later compile fails: the view hides it for the error.
    pub(super) document: Document,
    pub(super) error: Option<String>,
    /// Why a page of the last compile could not be drawn. The PDF is that
    /// compile's all the same, so only the preview is hidden for it.
    pub(super) undrawn: Option<String>,
}

/// The calls: what is running and what waits for it. It is not read by a render.
struct Jobs {
    compiler: Rc<dyn Compiler>,
    /// Counts the changes to the source. An answer for an earlier one is dropped.
    latest: Cell<u64>,
    /// The Markdown that waits for the call in flight to end, with its count.
    next: RefCell<Option<(u64, String)>>,
    /// Whether a task is taking from `next`.
    busy: Cell<bool>,
    /// Whether the call in flight has begun to compile: its worker has loaded,
    /// and only ending the worker can stop it.
    compiling: Rc<Cell<bool>>,
    /// Whether the worker has loaded and is still there. A source is chosen to be
    /// compiled only then.
    loaded: Cell<bool>,
}

impl Jobs {
    /// The Markdown that waits. One whose source has changed since is dropped:
    /// the source that replaced it is still to rest.
    fn take_next(&self) -> Option<(u64, String)> {
        let latest = self.latest.get();
        self.next.take().filter(|(count, _)| *count == latest)
    }

    /// Ends a compile that has begun for a source that has gone, and its worker
    /// with it. A worker that is still loading is left to load: no source is
    /// waiting on it, and the latest is sent when it is ready.
    fn stop_stale(&self) {
        if self.compiling.replace(false) {
            self.loaded.set(false);
            self.compiler.stop();
        }
    }
}

/// Where the compile stands. It is a handle to signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub(super) struct Pipeline {
    jobs: CopyValue<Rc<Jobs>>,
    /// The pause before the source is taken. Replacing it cancels it.
    waiting: Signal<Option<Timeout>>,
    /// The source that has rested, with its count.
    rested: Signal<Option<(u64, String)>>,
    outcome: Signal<Outcome>,
    pending: Signal<bool>,
}

/// The pipeline of a Tool that opens with `saved`, which, if it is not blank, is
/// compiled at once. Everything ends with the component: a call in flight is
/// dropped, and the compiler with it.
pub(super) fn use_pipeline(
    saved: impl FnOnce() -> String,
    to_markdown: ToMarkdown,
    compiler: impl FnOnce() -> Rc<dyn Compiler>,
) -> Pipeline {
    let first = use_hook(|| {
        let saved = saved();
        (!is_blank(&saved)).then_some((0, saved))
    });
    let jobs = use_hook(|| {
        CopyValue::new(Rc::new(Jobs {
            compiler: compiler(),
            latest: Cell::new(0),
            next: RefCell::new(None),
            busy: Cell::new(false),
            compiling: Rc::default(),
            loaded: Cell::new(false),
        }))
    });
    let pipeline = Pipeline {
        jobs,
        waiting: use_signal(|| None),
        pending: use_signal(|| first.is_some()),
        rested: use_signal(|| first),
        outcome: use_signal(Outcome::default),
    };
    // In an effect, so that the task it starts is this component's.
    use_effect(move || {
        if let Some((count, source)) = pipeline.rested.read().as_ref() {
            pipeline.take(*count, source, to_markdown);
        }
    });
    pipeline
}

impl Pipeline {
    pub(super) fn outcome(self) -> Outcome {
        self.outcome.cloned()
    }

    /// Whether the source on screen is still to be compiled.
    pub(super) fn pending(self) -> bool {
        (self.pending)()
    }

    /// The source is now `source`. A blank one clears the output at once; any
    /// other is compiled once it has rested.
    pub(super) fn changed(mut self, source: &str) {
        let jobs = self.jobs.cloned();
        let count = jobs.latest.get() + 1;
        jobs.latest.set(count);
        self.waiting.set(None);
        if is_blank(source) {
            self.rested.set(None);
            self.settle(&jobs, Outcome::default());
            return;
        }
        self.pending.set(true);
        let source = source.to_owned();
        let later = source.clone();
        let mut rested = self.rested;
        match Timeout::start(DEBOUNCE, move || rested.set(Some((count, later)))) {
            Ok(timeout) => self.waiting.set(Some(timeout)),
            // The host has no timers: the source rests at once.
            Err(_) => rested.set(Some((count, source))),
        }
    }

    /// Ends what runs and what waits, and shows `outcome`.
    fn settle(mut self, jobs: &Jobs, outcome: Outcome) {
        jobs.next.take();
        jobs.stop_stale();
        self.outcome.set(outcome);
        self.pending.set(false);
    }

    /// Asks for the compile of a source that has rested.
    fn take(self, count: u64, source: &str, to_markdown: ToMarkdown) {
        let jobs = self.jobs.cloned();
        if jobs.latest.get() != count {
            return;
        }
        match markdown_of(source, to_markdown) {
            Ok(Some(markdown)) => {
                jobs.next.replace(Some((count, markdown)));
                jobs.stop_stale();
                if !jobs.busy.replace(true) {
                    spawn(self.drive(jobs));
                }
            }
            Ok(None) => self.settle(&jobs, Outcome::default()),
            Err(error) => {
                let document = self.outcome.peek().document.clone();
                self.settle(
                    &jobs,
                    Outcome {
                        document,
                        error: Some(error),
                        undrawn: None,
                    },
                );
            }
        }
    }

    /// Shows `document`, of the compile of the source counted `count`, if that
    /// source is still the latest. The first one a compile shows holds its PDF,
    /// which is the source's, so Download is armed there and then and not once the
    /// last page is sanitised (#923); the pages follow into the preview. An edit
    /// disarms it again at once (`changed`, #1069).
    pub(super) fn show(mut self, count: u64, document: Document) {
        if self.jobs.cloned().latest.get() != count {
            return;
        }
        self.outcome.set(Outcome {
            document,
            error: None,
            undrawn: None,
        });
        self.pending.set(false);
    }

    /// Compiles what waits, one call at a time, until nothing does. A worker that
    /// has not loaded is waited for first, and what is compiled is then the
    /// latest source: the ones it replaced while the worker loaded are dropped.
    async fn drive(mut self, jobs: Rc<Jobs>) {
        while jobs.next.borrow().is_some() {
            let loading = if jobs.loaded.get() {
                Ok(())
            } else {
                jobs.compiler.ready().await
            };
            let Some((count, markdown)) = jobs.take_next() else {
                // Replaced by a source still to rest, or cleared: nothing to
                // compile. The worker has loaded all the same.
                jobs.loaded.set(loading.is_ok());
                break;
            };
            let answer = match loading {
                Ok(()) => {
                    jobs.loaded.set(true);
                    jobs.compiling.set(false);
                    let compiling = Rc::clone(&jobs.compiling);
                    let started = Box::new(move || compiling.set(true));
                    jobs.compiler.compile(markdown, started).await
                }
                Err(error) => Err(error),
            };
            jobs.compiling.set(false);
            // A worker that did not answer is gone, or ended: the next call
            // loads a new one. A refusal of the document leaves it as it was.
            if !matches!(answer, Ok(_) | Err(WorkerError::Handler(_))) {
                jobs.loaded.set(false);
            }
            if jobs.latest.get() != count {
                continue;
            }
            let last = self.outcome.peek().document.clone();
            // The PDF is shown as soon as it is read, and each page as it is
            // sanitised. That takes turns, and the source may change between them.
            let wanted = || jobs.latest.get() == count;
            // A page that was being sanitised when the source changed, or was
            // cleared, is not shown: `settle` has cleared the output, or the next
            // compile will replace it.
            let show = |document| self.show(count, document);
            let reading = read(answer, &last, wanted, show).await;
            if !wanted() {
                continue;
            }
            match reading {
                Reading::Gone => continue,
                Reading::Refused(error) => {
                    self.outcome.with_mut(|outcome| outcome.error = Some(error));
                }
                Reading::Undrawn(error) => {
                    self.outcome
                        .with_mut(|outcome| outcome.undrawn = Some(error));
                }
                Reading::Done => {}
            }
            self.pending.set(false);
        }
        jobs.busy.set(false);
    }
}
