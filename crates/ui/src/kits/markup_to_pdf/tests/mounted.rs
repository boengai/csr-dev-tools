//! The pipeline mounted over a stand-in worker, for the tests of what it compiles.

use std::cell::Cell;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Waker};

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use platform::worker::{Payload, WorkerError};

use super::super::pipeline::{Pipeline, use_pipeline};
use super::stand_in::StandIn;

#[derive(Clone, Default)]
struct Kept {
    pipeline: Rc<Cell<Option<Pipeline>>>,
    worker: StandIn,
    saved: &'static str,
}

fn app() -> Element {
    let kept = use_context::<Kept>();
    let worker = kept.worker.clone();
    let saved = kept.saved;
    let pipeline = use_pipeline(
        move || saved.to_owned(),
        |source| match source {
            "<bad>" => Err("no Markdown for this".to_owned()),
            "<empty>" => Ok(String::new()),
            _ => Ok(format!("md {source}")),
        },
        move || Rc::new(worker),
    );
    kept.pipeline.set(Some(pipeline));
    rsx! {}
}

pub(super) struct Mounted {
    pub(super) dom: VirtualDom,
    pub(super) pipeline: Pipeline,
    pub(super) worker: StandIn,
}

impl Mounted {
    pub(super) fn with_saved(saved: &'static str) -> Self {
        let kept = Kept {
            saved,
            ..Kept::default()
        };
        let mut dom = VirtualDom::new(app).with_root_context(kept.clone());
        dom.rebuild_in_place();
        let mut mounted = Self {
            dom,
            pipeline: kept.pipeline.get().expect("rendered"),
            worker: kept.worker,
        };
        mounted.settle();
        mounted
    }

    /// Lets the effects and tasks that are ready run. The host has no timers, so
    /// a source rests the moment it changes.
    pub(super) fn settle(&mut self) {
        for _ in 0..16 {
            self.dom.render_immediate(&mut NoOpMutations);
            let mut wait = pin!(self.dom.wait_for_work());
            if wait
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
            {
                break;
            }
        }
        self.dom.render_immediate(&mut NoOpMutations);
    }

    pub(super) fn type_source(&mut self, source: &str) {
        let pipeline = self.pipeline;
        self.dom.in_runtime(|| pipeline.changed(source));
        self.settle();
    }

    pub(super) fn answer(&mut self, index: usize, answer: Result<Payload, WorkerError>) {
        self.worker.answer(index, answer);
        self.settle();
    }

    /// The PDF shown, the pages shown, the error and whether a compile is awaited.
    pub(super) fn shown(&self) -> (Vec<u8>, usize, Option<String>, bool) {
        let pipeline = self.pipeline;
        self.dom.in_runtime(|| {
            let outcome = pipeline.outcome();
            (
                outcome.document.pdf.as_slice().to_vec(),
                outcome.document.pages.len(),
                outcome.error,
                pipeline.pending(),
            )
        })
    }
}
