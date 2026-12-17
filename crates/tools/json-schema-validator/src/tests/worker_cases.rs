//! The requests the worker is sent, what is made of its answers, and that a
//! check ends at its deadline and stops the worker when nobody waits for it.

use std::cell::{Cell, RefCell};
use std::future::{Future, Pending, Ready, pending, ready};
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use platform::worker::{Payload, WorkerError};

use super::super::worker::*;

/// A worker that answers with `reply`, or never, and counts what it is asked.
struct Stand<R> {
    reply: RefCell<Option<R>>,
    deadlines: RefCell<Vec<Duration>>,
    requests: RefCell<Vec<Vec<u8>>>,
    cancelled: Cell<u32>,
    in_flight: Rc<Cell<bool>>,
}

impl<R> Stand<R> {
    fn new(reply: R) -> Self {
        Self {
            reply: RefCell::new(Some(reply)),
            deadlines: RefCell::default(),
            requests: RefCell::default(),
            cancelled: Cell::new(0),
            in_flight: Rc::new(Cell::new(false)),
        }
    }
}

impl Engine for &Stand<Ready<Result<Payload, WorkerError>>> {
    type Reply = Ready<Result<Payload, WorkerError>>;

    fn call(&self, request: Vec<u8>, deadline: Duration) -> Self::Reply {
        self.requests.borrow_mut().push(request);
        self.deadlines.borrow_mut().push(deadline);
        self.reply.borrow_mut().take().expect("one call")
    }

    fn cancel(&self) {
        self.cancelled.set(self.cancelled.get() + 1);
    }

    fn has_pending(&self) -> bool {
        false
    }
}

/// A worker that is busy for good, as one is on a schema that never finishes.
struct Busy<'a>(&'a Stand<()>);

/// The call to a busy worker. Dropped, it is forgotten, as the bridge's call is:
/// the worker has nothing pending after that, and a guard that looks then finds
/// nothing to stop.
struct Forgotten(Rc<Cell<bool>>, Pending<Result<Payload, WorkerError>>);

impl Future for Forgotten {
    type Output = Result<Payload, WorkerError>;

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        std::pin::Pin::new(&mut self.1).poll(cx)
    }
}

impl Drop for Forgotten {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl Engine for Busy<'_> {
    type Reply = Forgotten;

    fn call(&self, request: Vec<u8>, deadline: Duration) -> Self::Reply {
        self.0.requests.borrow_mut().push(request);
        self.0.deadlines.borrow_mut().push(deadline);
        self.0.in_flight.set(true);
        Forgotten(Rc::clone(&self.0.in_flight), pending())
    }

    fn cancel(&self) {
        self.0.cancelled.set(self.0.cancelled.get() + 1);
        self.0.in_flight.set(false);
    }

    fn has_pending(&self) -> bool {
        self.0.in_flight.get()
    }
}

fn poll_once<T>(future: std::pin::Pin<&mut impl Future<Output = T>>) -> Poll<T> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

type Standing = Stand<Ready<Result<Payload, WorkerError>>>;

fn run(reply: Result<Payload, WorkerError>) -> (Result<String, String>, Standing) {
    let stand = Stand::new(ready(reply));
    let answer = {
        let mut check = pin!(check(&stand, "{}".to_owned(), "[]".to_owned()));
        let Poll::Ready(answer) = poll_once(check.as_mut()) else {
            unreachable!("a worker that has answered")
        };
        answer
    };
    (answer, stand)
}

#[test]
fn a_request_is_the_length_of_the_data_then_the_data_then_the_schema() {
    let request = request(r#"{"a":1}"#, r#"{"type":"object"}"#).unwrap();
    assert_eq!(request[..4], 7_u32.to_le_bytes());
    assert_eq!(&request[4..11], br#"{"a":1}"#);
    assert_eq!(&request[11..], br#"{"type":"object"}"#);
    assert_eq!(super::super::worker::request("", "").unwrap(), [0, 0, 0, 0]);
    let multibyte = super::super::worker::request("é", "ü").unwrap();
    assert_eq!(multibyte[..4], 2_u32.to_le_bytes(), "bytes, not characters");
}

#[test]
fn the_worker_is_sent_the_request_under_the_deadline() {
    let (_, stand) = run(Ok(Payload::text("{}")));
    assert_eq!(
        stand.requests.borrow()[0],
        super::super::worker::request("{}", "[]").unwrap()
    );
    assert_eq!(*stand.deadlines.borrow(), [DEADLINE]);
    assert_eq!(
        stand.cancelled.get(),
        0,
        "a call that ended is not cancelled"
    );
}

#[test]
fn the_deadline_is_ten_seconds_and_the_message_says_so() {
    assert_eq!(DEADLINE, Duration::from_secs(10));
    assert!(TIMED_OUT.contains("10 seconds"), "{TIMED_OUT}");
}

#[test]
fn the_text_of_a_reply_is_the_answer() {
    assert_eq!(
        run(Ok(Payload::text("{\n  \"a\": 1\n}"))).0,
        Ok("{\n  \"a\": 1\n}".to_owned())
    );
}

#[test]
fn a_refusal_of_the_worker_is_its_words_for_the_status_slot() {
    let message = "1 validation error:\n/name — must be string (keyword: type)";
    assert_eq!(
        run(Err(WorkerError::Handler(message.to_owned()))).0,
        Err(message.to_owned())
    );
}

#[test]
fn a_call_that_timed_out_says_so_in_the_status_slot() {
    assert_eq!(run(Err(WorkerError::TimedOut)).0, Err(TIMED_OUT.to_owned()));
}

#[test]
fn a_worker_that_failed_or_answered_in_bytes_says_it_stopped() {
    assert_eq!(
        run(Err(WorkerError::Failed("unreachable".to_owned()))).0,
        Err(FAILED.to_owned())
    );
    assert_eq!(run(Ok(Payload::bytes([1]))).0, Err(FAILED.to_owned()));
}

#[test]
fn a_call_that_was_cancelled_or_never_started_is_an_error_not_an_answer() {
    assert_eq!(run(Err(WorkerError::Cancelled)).0, Err(STOPPED.to_owned()));
    assert_eq!(
        run(Err(WorkerError::Unsupported)).0,
        Err("no browser to start a worker in".to_owned())
    );
}

/// A check nobody waits for any more, because the input changed or the Tool
/// closed, stops the worker: dropping the reply would leave it going.
#[test]
fn a_check_dropped_while_the_worker_is_busy_terminates_it() {
    let stand = Stand::new(());
    {
        let mut check = pin!(check(Busy(&stand), "{}".to_owned(), "[]".to_owned()));
        assert!(poll_once(check.as_mut()).is_pending());
        assert!(stand.in_flight.get());
        assert_eq!(stand.cancelled.get(), 0, "while it is wanted");
    }
    assert_eq!(stand.cancelled.get(), 1);
    assert!(!stand.in_flight.get());
}

/// The worker is the one the next check uses: a check that was never started
/// has nothing to stop.
#[test]
fn a_check_dropped_before_it_was_polled_stops_nothing() {
    let stand = Stand::new(());
    drop(check(Busy(&stand), "{}".to_owned(), "[]".to_owned()));
    assert_eq!(stand.cancelled.get(), 0);
    assert!(stand.requests.borrow().is_empty());
}

/// A call the engine no longer holds, as after it was cancelled by a deadline, is
/// not cancelled again: `cancel` would end the next check's call.
#[test]
fn a_check_dropped_after_the_worker_had_gone_cancels_nothing() {
    let stand = Stand::new(());
    {
        let mut check = pin!(check(Busy(&stand), "{}".to_owned(), "[]".to_owned()));
        assert!(poll_once(check.as_mut()).is_pending());
        stand.in_flight.set(false);
    }
    assert_eq!(stand.cancelled.get(), 0);
}
