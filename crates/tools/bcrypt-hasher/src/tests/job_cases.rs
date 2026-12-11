//! A tab's run, as `main`'s `useAsyncAction` spec holds it: the latest run
//! wins, a cancelled run says nothing, and a failed one is told once.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use crate::job::{Job, use_job};
use crate::worker::Failure;

thread_local! {
    static JOB: Cell<Option<Job<u32>>> = const { Cell::new(None) };
    static FAILURES: Cell<u32> = const { Cell::new(0) };
    static COST: Cell<Option<Signal<String>>> = const { Cell::new(None) };
}

fn app() -> Element {
    let job = use_job::<u32>();
    let cost = use_signal(|| "10".to_owned());
    JOB.with(|slot| slot.set(Some(job)));
    COST.with(|slot| slot.set(Some(cost)));
    VNode::empty()
}

/// What a gate holds: the answer, once it is given, and the task waiting for it.
type Waiting = (Option<Result<u32, Failure>>, Option<Waker>);

/// An answer that arrives when the test says so, as the worker's does.
#[derive(Clone, Default)]
struct Gate(Rc<RefCell<Waiting>>);

impl Gate {
    fn open(&self, answer: Result<u32, Failure>) {
        let mut state = self.0.borrow_mut();
        state.0 = Some(answer);
        if let Some(waker) = state.1.take() {
            waker.wake();
        }
    }
}

impl Future for Gate {
    type Output = Result<u32, Failure>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.0.borrow_mut();
        if let Some(answer) = state.0.take() {
            return Poll::Ready(answer);
        }
        state.1 = Some(context.waker().clone());
        Poll::Pending
    }
}

struct World {
    dom: VirtualDom,
    job: Job<u32>,
}

fn world() -> World {
    FAILURES.with(|failures| failures.set(0));
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let job = JOB.with(Cell::take).unwrap();
    World { dom, job }
}

impl World {
    fn start(&self, gate: &Gate) {
        let (job, gate) = (self.job, gate.clone());
        self.dom.in_scope(ScopeId::APP, || {
            job.start(gate, || {
                FAILURES.with(|failures| failures.set(failures.get() + 1));
            });
        });
    }

    /// Lets the tasks that were woken run.
    fn settle(&mut self) {
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..4 {
            match std::pin::pin!(self.dom.wait_for_work()).poll(&mut context) {
                Poll::Ready(()) | Poll::Pending => {}
            }
        }
    }

    fn pending(&self) -> bool {
        *self.job.pending.peek()
    }

    fn result(&self) -> Option<u32> {
        *self.job.result.peek()
    }
}

#[test]
fn a_run_is_pending_until_it_answers_and_then_has_its_result() {
    let mut world = world();
    let gate = Gate::default();
    world.start(&gate);
    assert!(world.pending());
    assert_eq!(world.result(), None);
    gate.open(Ok(7));
    world.settle();
    assert!(!world.pending());
    assert_eq!(world.result(), Some(7));
}

#[test]
fn a_new_run_hides_the_result_of_the_last() {
    let mut world = world();
    let first = Gate::default();
    world.start(&first);
    first.open(Ok(1));
    world.settle();
    assert_eq!(world.result(), Some(1));
    world.start(&Gate::default());
    assert_eq!(world.result(), None);
    assert!(world.pending());
}

#[test]
fn a_cancelled_run_has_no_result_and_says_nothing() {
    let mut world = world();
    let gate = Gate::default();
    world.start(&gate);
    gate.open(Err(Failure::Cancelled));
    world.settle();
    assert!(!world.pending());
    assert_eq!(world.result(), None);
    assert_eq!(FAILURES.with(Cell::get), 0);
}

#[test]
fn a_failed_run_is_told_once_and_is_not_pending() {
    let mut world = world();
    let gate = Gate::default();
    world.start(&gate);
    gate.open(Err(Failure::Failed));
    world.settle();
    assert!(!world.pending());
    assert_eq!(world.result(), None);
    assert_eq!(FAILURES.with(Cell::get), 1);
}

#[test]
fn the_latest_run_wins_and_an_answer_for_an_earlier_one_is_dropped() {
    let mut world = world();
    let (earlier, later) = (Gate::default(), Gate::default());
    world.start(&earlier);
    world.start(&later);
    earlier.open(Ok(1));
    world.settle();
    assert!(world.pending(), "the later run is still waited for");
    assert_eq!(world.result(), None);
    later.open(Ok(2));
    world.settle();
    assert!(!world.pending());
    assert_eq!(world.result(), Some(2));
}

#[test]
fn a_reset_hides_the_result_and_leaves_a_run_alone() {
    let mut world = world();
    let gate = Gate::default();
    world.start(&gate);
    gate.open(Ok(5));
    world.settle();
    world.dom.in_scope(ScopeId::APP, || world.job.reset());
    assert_eq!(world.result(), None);
    assert!(!world.pending());
}

/// `main`'s `handleRoundsChange` (#858): a different cost drops the hash that
/// was made at the old one, as a new password does, and the same cost keeps it.
#[test]
fn a_different_cost_hides_the_result_and_the_same_cost_keeps_it() {
    let mut world = world();
    let cost = COST.with(Cell::take).unwrap();
    let gate = Gate::default();
    world.start(&gate);
    gate.open(Ok(5));
    world.settle();
    assert_eq!(world.result(), Some(5));

    world
        .dom
        .in_scope(ScopeId::APP, || world.job.change(cost, "10".to_owned()));
    assert_eq!(world.result(), Some(5), "the same cost keeps the hash");
    assert_eq!(*cost.peek(), "10");

    world
        .dom
        .in_scope(ScopeId::APP, || world.job.change(cost, "12".to_owned()));
    assert_eq!(world.result(), None, "another cost drops it");
    assert_eq!(*cost.peek(), "12");
}

/// A cost picked while nothing is shown leaves a run alone: the select is
/// disabled while one goes, so this is the tab at rest.
#[test]
fn a_cost_picked_after_a_reset_sets_the_field_and_shows_nothing() {
    let world = world();
    let cost = COST.with(Cell::take).unwrap();
    world
        .dom
        .in_scope(ScopeId::APP, || world.job.change(cost, "16".to_owned()));
    assert_eq!(*cost.peek(), "16");
    assert_eq!(world.result(), None);
    assert!(!world.pending());
}
