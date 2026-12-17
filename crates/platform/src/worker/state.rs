//! The bridge's state machine, with no browser in it (ADR-0033 §4): message
//! ids, one pending entry per call, the abort rules and the lazy worker. A
//! [`Host`] is what it runs on: the browser's `Worker` and `setTimeout` in
//! [`super::web`], a recording stand-in in the native tests.
//!
//! Nothing here calls user code or wakes a task while the state is borrowed: a
//! progress callback may call back into the bridge, and a woken task may poll.
//! Effects are collected under the borrow and run after it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::task::Waker;

mod call;
mod host;

pub(super) use call::Call;
use call::{Outcome, Shared};
pub(super) use host::{Event, Host, Reply, Sink, id_from_number};

use super::{CallOptions, Payload, WorkerError};
use crate::Error;

type OnProgress = Rc<dyn Fn(f64)>;

struct Pending<T> {
    slot: Shared,
    on_progress: Option<OnProgress>,
    /// Held so that it is cleared when the call ends, however it ends.
    _timer: Option<T>,
}

/// Work for after the state is released.
struct Effects<T> {
    wakers: Vec<Waker>,
    progress: Vec<(OnProgress, f64)>,
    /// Calls that ended. Their progress callback may own anything, a `Call` of
    /// this bridge included, whose drop borrows the state: so they are dropped
    /// here, not where they were taken out of it.
    ended: Vec<Pending<T>>,
}

impl<T> Default for Effects<T> {
    fn default() -> Self {
        Self {
            wakers: Vec::new(),
            progress: Vec::new(),
            ended: Vec::new(),
        }
    }
}

impl<T> Effects<T> {
    fn run(self) {
        for (callback, value) in self.progress {
            callback(value);
        }
        for waker in self.wakers {
            waker.wake();
        }
        drop(self.ended);
    }

    /// Ends a call that left the pending table with `outcome`, unless it has one.
    fn end(&mut self, pending: Pending<T>, outcome: Outcome) {
        let mut slot = pending.slot.borrow_mut();
        if slot.outcome.is_none() {
            slot.outcome = Some(outcome);
            self.wakers.extend(slot.waker.take());
        }
        drop(slot);
        self.ended.push(pending);
    }
}

struct Inner<H: Host> {
    host: H,
    me: Weak<RefCell<Self>>,
    worker: Option<H::Worker>,
    /// Counts the workers the bridge has dropped.
    generation: u64,
    last_id: u32,
    pending: HashMap<u32, Pending<H::Timer>>,
}

impl<H: Host> Inner<H> {
    /// An id no call in flight has. One id per call, a worker's late reply to a
    /// call that is gone matches nothing.
    fn fresh_id(&mut self) -> u32 {
        loop {
            self.last_id = self.last_id.wrapping_add(1);
            if !self.pending.contains_key(&self.last_id) {
                return self.last_id;
            }
        }
    }

    /// Drops the worker and ends every call in flight with `error`.
    fn abort(&mut self, error: &WorkerError, effects: &mut Effects<H::Timer>) {
        if let Some(worker) = self.worker.take() {
            self.host.terminate(worker);
        }
        self.generation += 1;
        for (_, pending) in self.pending.drain() {
            effects.end(pending, Err(error.clone()));
        }
    }

    fn finish(&mut self, id: u32, outcome: Outcome, effects: &mut Effects<H::Timer>) {
        if let Some(pending) = self.pending.remove(&id) {
            effects.end(pending, outcome);
        }
    }
}

impl<H: Host> Drop for Inner<H> {
    /// The last handle is gone: no call may wait on a worker nobody keeps.
    fn drop(&mut self) {
        let mut effects = Effects::default();
        self.abort(&WorkerError::Cancelled, &mut effects);
        effects.run();
    }
}

pub(super) struct Core<H: Host>(Rc<RefCell<Inner<H>>>);

impl<H: Host> Clone for Core<H> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<H: Host> Core<H> {
    pub(super) fn new(host: H) -> Self {
        Self(Rc::new_cyclic(|me| {
            RefCell::new(Inner {
                host,
                me: me.clone(),
                worker: None,
                generation: 0,
                last_id: 0,
                pending: HashMap::new(),
            })
        }))
    }

    /// Starts a call now, spawning the worker if there is none. The request is
    /// posted before this returns, as a promise's executor runs at once.
    pub(super) fn call(&self, payload: Payload, options: CallOptions) -> Call<H> {
        let slot = Shared::default();
        let link = match self.start(payload, options, &slot) {
            Ok(id) => Some((Rc::downgrade(&self.0), id)),
            Err(error) => {
                slot.borrow_mut().outcome = Some(Err(error.into()));
                None
            }
        };
        Call { slot, link }
    }

    fn start(&self, payload: Payload, options: CallOptions, slot: &Shared) -> Result<u32, Error> {
        let mut guard = self.0.borrow_mut();
        let inner = &mut *guard;
        let id = inner.fresh_id();
        let worker = match &mut inner.worker {
            Some(worker) => worker,
            empty => {
                let me = inner.me.clone();
                let sink: Sink = Rc::new(move |generation, event| {
                    if let Some(inner) = me.upgrade() {
                        Self(inner).handle(generation, event);
                    }
                });
                empty.insert(inner.host.spawn(inner.generation, sink)?)
            }
        };
        let timer = options
            .timeout
            .map(|after| {
                let me = inner.me.clone();
                let generation = inner.generation;
                inner.host.timer(
                    after,
                    Box::new(move || {
                        if let Some(inner) = me.upgrade() {
                            Self(inner).time_out(generation);
                        }
                    }),
                )
            })
            .transpose()?;
        inner.host.post(worker, id, payload)?;
        inner.pending.insert(
            id,
            Pending {
                slot: Rc::clone(slot),
                on_progress: options.on_progress,
                _timer: timer,
            },
        );
        Ok(id)
    }

    /// A call's time ran out: terminating the worker is the only way to stop a
    /// runaway job, and it takes every other call in flight with it.
    fn time_out(&self, generation: u64) {
        self.abort_if(
            |inner| inner.generation == generation,
            &WorkerError::TimedOut,
        );
    }

    /// Terminates the worker and ends every call in flight with `Cancelled`.
    /// With no worker there is nothing to do.
    pub(super) fn cancel(&self) {
        self.abort_if(|inner| inner.worker.is_some(), &WorkerError::Cancelled);
    }

    fn abort_if(&self, when: impl Fn(&Inner<H>) -> bool, error: &WorkerError) {
        let mut effects = Effects::default();
        {
            let mut inner = self.0.borrow_mut();
            if when(&inner) {
                inner.abort(error, &mut effects);
            }
        }
        effects.run();
    }

    /// Makes the next id the one after `id`, to reach the wrap in a test.
    #[cfg(test)]
    pub(super) fn set_last_id(&self, id: u32) {
        self.0.borrow_mut().last_id = id;
    }

    pub(super) fn has_pending(&self) -> bool {
        !self.0.borrow().pending.is_empty()
    }

    fn handle(&self, generation: u64, event: Event) {
        let mut effects = Effects::default();
        {
            let mut inner = self.0.borrow_mut();
            if generation != inner.generation {
                return;
            }
            match event {
                Event::Failure(message) => inner.abort(&WorkerError::Failed(message), &mut effects),
                Event::Message { id, reply } => match reply {
                    Reply::Progress(value) => {
                        let callback = inner
                            .pending
                            .get(&id)
                            .and_then(|pending| pending.on_progress.clone());
                        effects
                            .progress
                            .extend(callback.map(|callback| (callback, value)));
                    }
                    Reply::Result(payload) => inner.finish(id, Ok(payload), &mut effects),
                    Reply::Error(message) => {
                        inner.finish(id, Err(WorkerError::Handler(message)), &mut effects);
                    }
                    Reply::Malformed(message) => {
                        inner.finish(id, Err(WorkerError::Failed(message)), &mut effects);
                    }
                },
            }
        }
        effects.run();
    }

    /// A call's future was dropped: nobody waits for it, so it is forgotten and
    /// its timer cleared. The worker keeps running (use [`Self::cancel`]), and
    /// its late reply matches nothing.
    fn forget(&self, id: u32, slot: &Shared) {
        let removed = {
            let mut inner = self.0.borrow_mut();
            if inner
                .pending
                .get(&id)
                .is_some_and(|pending| Rc::ptr_eq(&pending.slot, slot))
            {
                inner.pending.remove(&id)
            } else {
                None
            }
        };
        // Dropped with the state released: its timer's drop is the browser's.
        drop(removed);
    }
}

/// The state machine on a recording host: what it spawns, posts, terminates
/// and clears, and what each call ends with.
#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::future::Future;
    use std::pin::Pin;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Duration;

    use super::{Call, Core, Event, Host, Reply, Sink, id_from_number};
    use crate::Error;
    use crate::worker::{CallOptions, Payload, WorkerError};

    /// A timer's flag (set until it is dropped) and the call that it makes.
    type TimerCell = (Rc<Cell<bool>>, Option<Box<dyn FnOnce()>>);

    #[derive(Default)]
    struct Log {
        spawned: u32,
        terminated: Vec<u32>,
        posts: Vec<(u32, Payload)>,
        sinks: Vec<(u64, Sink)>,
        timers: Vec<TimerCell>,
        fail_spawn: bool,
        fail_post: bool,
    }

    #[derive(Clone, Default)]
    struct Fake(Rc<RefCell<Log>>);

    struct Worker(u32);

    /// Clears its flag when dropped, as a `Timeout` clears the browser's timer.
    struct Timer(Rc<Cell<bool>>);

    impl Drop for Timer {
        fn drop(&mut self) {
            self.0.set(false);
        }
    }

    impl Host for Fake {
        type Worker = Worker;
        type Timer = Timer;

        fn spawn(&self, generation: u64, sink: Sink) -> Result<Worker, Error> {
            let mut log = self.0.borrow_mut();
            if log.fail_spawn {
                return Err(Error::Browser {
                    call: "new Worker",
                    message: "SecurityError".into(),
                });
            }
            log.spawned += 1;
            log.sinks.push((generation, sink));
            Ok(Worker(log.spawned))
        }

        fn post(&self, _: &Worker, id: u32, payload: Payload) -> Result<(), Error> {
            let mut log = self.0.borrow_mut();
            if log.fail_post {
                return Err(Error::Browser {
                    call: "Worker.postMessage",
                    message: "DataCloneError".into(),
                });
            }
            log.posts.push((id, payload));
            Ok(())
        }

        fn terminate(&self, worker: Worker) {
            self.0.borrow_mut().terminated.push(worker.0);
        }

        fn timer(&self, _: Duration, fire: Box<dyn FnOnce()>) -> Result<Timer, Error> {
            let live = Rc::new(Cell::new(true));
            self.0
                .borrow_mut()
                .timers
                .push((Rc::clone(&live), Some(fire)));
            Ok(Timer(live))
        }
    }

    impl Fake {
        /// Delivers `event` as the `nth` worker spawned (from 0) sent it.
        fn emit_from(&self, nth: usize, event: Event) {
            let (generation, sink) = {
                let log = self.0.borrow();
                (log.sinks[nth].0, Rc::clone(&log.sinks[nth].1))
            };
            sink(generation, event);
        }

        fn emit(&self, event: Event) {
            let last = self.0.borrow().sinks.len() - 1;
            self.emit_from(last, event);
        }

        fn reply(&self, id: u32, reply: Reply) {
            self.emit(Event::Message { id, reply });
        }

        /// Fires the `nth` timer if it is still set.
        fn fire(&self, nth: usize) {
            let fire = {
                let mut log = self.0.borrow_mut();
                let (live, fire) = &mut log.timers[nth];
                if live.get() { fire.take() } else { None }
            };
            if let Some(fire) = fire {
                fire();
            }
        }

        fn timer_is_set(&self, nth: usize) -> bool {
            self.0.borrow().timers[nth].0.get()
        }

        fn assert_none_terminated(&self) {
            assert_eq!(self.0.borrow().terminated.len(), 0);
        }

        fn posted(&self) -> Vec<u32> {
            self.0.borrow().posts.iter().map(|(id, _)| *id).collect()
        }
    }

    fn bridge() -> (Core<Fake>, Fake) {
        let host = Fake::default();
        (Core::new(host.clone()), host)
    }

    fn text(text: &str) -> Payload {
        Payload::text(text)
    }

    fn call(core: &Core<Fake>, request: &str) -> Call<Fake> {
        core.call(text(request), CallOptions::new())
    }

    /// Counts its wakes.
    #[derive(Default)]
    struct Wakes(AtomicU32);

    impl Wake for Wakes {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn poll(call: &mut Call<Fake>) -> Poll<Result<Payload, WorkerError>> {
        Pin::new(call).poll(&mut Context::from_waker(Waker::noop()))
    }

    #[expect(
        clippy::panic_in_result_fn,
        reason = "a test helper: a call that is not ready fails the test"
    )]
    fn ready(call: &mut Call<Fake>) -> Result<Payload, WorkerError> {
        match poll(call) {
            Poll::Ready(outcome) => outcome,
            Poll::Pending => panic!("the call is still pending"),
        }
    }

    #[test]
    fn the_worker_is_spawned_by_the_first_call_and_kept() {
        let (core, host) = bridge();
        assert_eq!(host.0.borrow().spawned, 0);
        let _first = call(&core, "a");
        let _second = call(&core, "b");
        assert_eq!(host.0.borrow().spawned, 1);
    }

    #[test]
    fn the_request_is_posted_at_once_with_an_id_of_its_own() {
        let (core, host) = bridge();
        let _a = call(&core, "a");
        let _b = call(&core, "b");
        assert_eq!(host.posted(), [1, 2]);
        assert_eq!(host.0.borrow().posts[1].1, text("b"));
    }

    #[test]
    fn replies_are_matched_by_id_whatever_their_order() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let mut b = call(&core, "b");
        host.reply(2, Reply::Result(text("for b")));
        assert!(poll(&mut a).is_pending());
        assert_eq!(ready(&mut b), Ok(text("for b")));
        host.reply(1, Reply::Result(Payload::bytes([1, 2])));
        assert_eq!(ready(&mut a), Ok(Payload::bytes([1, 2])));
        assert!(!core.has_pending());
    }

    #[test]
    fn an_error_reply_ends_that_call_alone_and_keeps_the_worker() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let b = call(&core, "b");
        host.reply(1, Reply::Error("boom".into()));
        assert_eq!(ready(&mut a), Err(WorkerError::Handler("boom".into())));
        assert!(core.has_pending());
        host.assert_none_terminated();
        drop(b);
    }

    #[test]
    fn a_reply_that_is_not_a_message_of_the_protocol_ends_its_call() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        host.reply(1, Reply::Malformed("neither text nor bytes".into()));
        assert_eq!(
            ready(&mut a),
            Err(WorkerError::Failed("neither text nor bytes".into()))
        );
    }

    #[test]
    fn progress_goes_to_its_own_call_and_ends_nothing() {
        let (core, host) = bridge();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        let mut a = core.call(
            text("a"),
            CallOptions::new().on_progress(move |n| sink.borrow_mut().push(n)),
        );
        let mut b = call(&core, "b");
        host.reply(1, Reply::Progress(0.25));
        host.reply(2, Reply::Progress(0.5));
        host.reply(1, Reply::Progress(0.75));
        assert_eq!(*seen.borrow(), [0.25, 0.75]);
        assert!(poll(&mut a).is_pending() && poll(&mut b).is_pending());
        host.reply(1, Reply::Result(text("done")));
        host.reply(1, Reply::Progress(1.0));
        assert_eq!(*seen.borrow(), [0.25, 0.75]);
        assert_eq!(ready(&mut a), Ok(text("done")));
    }

    #[test]
    fn a_reply_to_an_id_nobody_has_is_ignored() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        host.reply(99, Reply::Result(text("stray")));
        host.reply(99, Reply::Error("stray".into()));
        host.reply(99, Reply::Progress(0.5));
        assert!(poll(&mut a).is_pending());
    }

    #[test]
    fn a_failing_worker_ends_every_call_and_is_dropped_and_replaced() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let mut b = call(&core, "b");
        host.emit(Event::Failure("it threw".into()));
        let failed = Err(WorkerError::Failed("it threw".into()));
        assert_eq!(ready(&mut a), failed);
        assert_eq!(ready(&mut b), failed);
        assert_eq!(host.0.borrow().terminated, [1]);
        assert!(!core.has_pending());

        // Ids go on counting: they are the bridge's, not one worker's.
        let mut c = call(&core, "c");
        assert_eq!(host.0.borrow().spawned, 2);
        host.reply(3, Reply::Result(text("from the new worker")));
        assert_eq!(ready(&mut c), Ok(text("from the new worker")));
    }

    #[test]
    fn what_a_dropped_worker_sends_late_is_ignored() {
        let (core, host) = bridge();
        let _a = call(&core, "a");
        core.cancel();
        let mut b = call(&core, "b");
        // The first worker's messages, one with the id that the new worker's call has.
        host.emit_from(
            0,
            Event::Message {
                id: 2,
                reply: Reply::Result(text("stale")),
            },
        );
        host.emit_from(0, Event::Failure("stale".into()));
        assert!(poll(&mut b).is_pending());
        host.emit_from(
            1,
            Event::Message {
                id: 2,
                reply: Reply::Result(text("fresh")),
            },
        );
        assert_eq!(ready(&mut b), Ok(text("fresh")));
    }

    #[test]
    fn cancel_terminates_the_worker_and_ends_every_call_with_cancelled() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let mut b = call(&core, "b");
        core.cancel();
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
        assert_eq!(ready(&mut b), Err(WorkerError::Cancelled));
        assert_eq!(host.0.borrow().terminated, [1]);
        assert!(!core.has_pending());
        let _c = call(&core, "c");
        assert_eq!(host.0.borrow().spawned, 2);
    }

    #[test]
    fn cancel_with_no_worker_does_nothing() {
        let (core, host) = bridge();
        core.cancel();
        host.assert_none_terminated();
        let _a = call(&core, "a");
        core.cancel();
        core.cancel();
        assert_eq!(host.0.borrow().terminated, [1]);
    }

    #[test]
    fn a_timeout_ends_every_call_with_timed_out_and_terminates_the_worker() {
        let (core, host) = bridge();
        let mut slow = core.call(
            text("slow"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        let mut other = call(&core, "other");
        host.fire(0);
        assert_eq!(ready(&mut slow), Err(WorkerError::TimedOut));
        assert_eq!(ready(&mut other), Err(WorkerError::TimedOut));
        assert_eq!(host.0.borrow().terminated, [1]);
    }

    #[test]
    fn a_call_that_ends_clears_its_timer() {
        let (core, host) = bridge();
        let mut a = core.call(
            text("a"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        assert!(host.timer_is_set(0));
        host.reply(1, Reply::Result(text("done")));
        assert!(!host.timer_is_set(0));
        host.fire(0);
        assert_eq!(ready(&mut a), Ok(text("done")));
        host.assert_none_terminated();
    }

    #[test]
    fn a_timer_of_a_worker_that_was_dropped_cannot_end_the_new_worker_s_calls() {
        let (core, host) = bridge();
        let _a = core.call(
            text("a"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        core.cancel();
        assert!(!host.timer_is_set(0));
        let mut b = call(&core, "b");
        host.fire(0);
        assert!(poll(&mut b).is_pending());
        assert_eq!(host.0.borrow().terminated, [1]);
    }

    #[test]
    fn a_dropped_call_is_forgotten_with_its_timer_and_its_late_reply_ignored() {
        let (core, host) = bridge();
        let a = core.call(
            text("a"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        let mut b = call(&core, "b");
        drop(a);
        assert!(!host.timer_is_set(0));
        assert!(core.has_pending());
        host.reply(1, Reply::Result(text("late")));
        host.reply(2, Reply::Result(text("b")));
        assert_eq!(ready(&mut b), Ok(text("b")));
        assert!(!core.has_pending());
        host.assert_none_terminated();
    }

    #[test]
    fn a_call_that_has_ended_forgets_nothing_when_dropped() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let _b = call(&core, "b");
        host.reply(1, Reply::Result(text("a")));
        assert_eq!(ready(&mut a), Ok(text("a")));
        drop(a);
        assert!(core.has_pending());
    }

    #[test]
    fn a_spawn_that_fails_is_an_error_for_that_call_and_nothing_stays_pending() {
        let (core, host) = bridge();
        host.0.borrow_mut().fail_spawn = true;
        let mut a = call(&core, "a");
        assert_eq!(
            ready(&mut a),
            Err(WorkerError::Browser {
                call: "new Worker",
                message: "SecurityError".into()
            })
        );
        assert!(!core.has_pending());
        host.0.borrow_mut().fail_spawn = false;
        let _b = call(&core, "b");
        assert_eq!(host.0.borrow().spawned, 1);
    }

    #[test]
    fn a_request_that_cannot_be_posted_fails_that_call_and_leaves_the_others() {
        let (core, host) = bridge();
        let _a = core.call(
            text("a"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        host.0.borrow_mut().fail_post = true;
        let mut b = core.call(
            text("b"),
            CallOptions::new().timeout(Duration::from_secs(2)),
        );
        assert_eq!(
            ready(&mut b),
            Err(WorkerError::Browser {
                call: "Worker.postMessage",
                message: "DataCloneError".into()
            })
        );
        assert!(core.has_pending());
        assert!(host.timer_is_set(0));
        assert!(!host.timer_is_set(1));
        host.assert_none_terminated();
    }

    #[test]
    fn dropping_the_last_handle_ends_every_call_and_terminates_the_worker() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let other = core.clone();
        drop(core);
        assert!(poll(&mut a).is_pending());
        drop(other);
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
        assert_eq!(host.0.borrow().terminated, [1]);
    }

    #[test]
    fn an_end_wakes_the_task_that_polled_the_call() {
        let (core, host) = bridge();
        let mut a = call(&core, "a");
        let wakes = Arc::new(Wakes::default());
        let waker = Waker::from(Arc::clone(&wakes));
        assert!(
            Pin::new(&mut a)
                .poll(&mut Context::from_waker(&waker))
                .is_pending()
        );
        host.reply(1, Reply::Result(text("done")));
        assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_progress_callback_may_call_the_bridge_again() {
        let (core, host) = bridge();
        let again = core.clone();
        let mut a = core.call(
            text("a"),
            CallOptions::new().on_progress(move |_| again.cancel()),
        );
        host.reply(1, Reply::Progress(0.5));
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
    }

    /// A call whose progress callback owns another call of the bridge.
    fn owning(core: &Core<Fake>, owned: Call<Fake>) -> Call<Fake> {
        core.call(
            text("a"),
            CallOptions::new().on_progress(move |_| {
                let _ = &owned;
            }),
        )
    }

    #[test]
    fn a_call_that_ends_may_drop_a_call_of_the_bridge_its_callback_owns() {
        let (core, host) = bridge();
        let b = call(&core, "b");
        let mut a = owning(&core, b);
        host.reply(2, Reply::Result(text("a")));
        assert_eq!(ready(&mut a), Ok(text("a")));
        // `b` went with the callback, so nothing waits on its reply.
        assert!(!core.has_pending());
    }

    #[test]
    fn an_abort_may_drop_a_call_of_the_bridge_a_callback_owns() {
        let (core, _host) = bridge();
        let b = call(&core, "b");
        let mut a = owning(&core, b);
        core.cancel();
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
        assert!(!core.has_pending());
    }

    #[test]
    fn dropping_the_last_handle_may_drop_a_call_a_callback_owns() {
        let (core, _host) = bridge();
        let b = call(&core, "b");
        let mut a = owning(&core, b);
        drop(core);
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
    }

    thread_local! {
        /// The bridge that a `CancelsOnDrop` cancels: a waker must be `Send`, a bridge is not.
        static TO_CANCEL: RefCell<Option<Core<Fake>>> = const { RefCell::new(None) };
    }

    /// A waker that cancels the bridge when its last clone is dropped.
    struct CancelsOnDrop;

    #[expect(clippy::manual_noop_waker, reason = "only its drop matters here")]
    impl Wake for CancelsOnDrop {
        fn wake(self: Arc<Self>) {}
    }

    impl Drop for CancelsOnDrop {
        fn drop(&mut self) {
            if let Some(core) = TO_CANCEL.with(|core| core.borrow_mut().take()) {
                core.cancel();
            }
        }
    }

    #[test]
    fn a_waker_that_cancels_when_replaced_does_not_break_the_poll() {
        let (core, _host) = bridge();
        let mut a = call(&core, "a");
        TO_CANCEL.with(|cell| *cell.borrow_mut() = Some(core.clone()));
        let first = Waker::from(Arc::new(CancelsOnDrop));
        assert!(
            Pin::new(&mut a)
                .poll(&mut Context::from_waker(&first))
                .is_pending()
        );
        drop(first);
        // Polling with another waker drops the first one's last clone, which cancels.
        let wakes = Arc::new(Wakes::default());
        let second = Waker::from(Arc::clone(&wakes));
        assert!(
            Pin::new(&mut a)
                .poll(&mut Context::from_waker(&second))
                .is_pending()
        );
        // The cancel ended the call, and woke the waker that was just stored.
        assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
        assert_eq!(ready(&mut a), Err(WorkerError::Cancelled));
    }

    #[test]
    fn an_id_a_call_in_flight_has_is_not_given_again() {
        let (core, host) = bridge();
        let _first = call(&core, "first");
        core.set_last_id(u32::MAX - 1);
        let _a = call(&core, "a");
        let _b = call(&core, "b");
        // After `u32::MAX` the id wraps to 0, then to 1, which `first` still has.
        let _c = call(&core, "c");
        assert_eq!(host.posted(), [1, u32::MAX, 0, 2]);
    }

    #[test]
    fn only_a_whole_number_a_call_can_have_is_an_id() {
        assert_eq!(id_from_number(7.0), Some(7));
        assert_eq!(id_from_number(0.0), Some(0));
        assert_eq!(id_from_number(f64::from(u32::MAX)), Some(u32::MAX));
        assert_eq!(id_from_number(f64::from(u32::MAX) + 1.0), None);
        assert_eq!(id_from_number(-1.0), None);
        assert_eq!(id_from_number(1.5), None);
        assert_eq!(id_from_number(f64::NAN), None);
        assert_eq!(id_from_number(f64::INFINITY), None);
    }
}
