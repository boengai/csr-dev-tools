//! The requests the worker is sent, and what is made of its answers.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use platform::worker::{Payload, WorkerError};

use super::super::worker::*;
use super::HASH;

/// What the future is ready with, or panics if it waits.
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut context = Context::from_waker(Waker::noop());
    let Poll::Ready(value) = pin!(future).poll(&mut context) else {
        unreachable!("the host settles at once")
    };
    value
}

#[test]
fn a_hash_request_is_1_the_cost_the_salt_and_the_password() {
    let salt = [7_u8; 16];
    let request = hash_request("pässword", 12, salt);
    assert_eq!(request[0], 1);
    assert_eq!(request[1], 12);
    assert_eq!(request[2..18], salt);
    assert_eq!(&request[18..], "pässword".as_bytes());
    assert_eq!(hash_request("", 4, salt).len(), 18);
}

#[test]
fn a_password_is_sent_as_far_as_bcrypt_reads_it() {
    let salt = [0; 16];
    let long = "x".repeat(100_000);
    assert_eq!(hash_request(&long, 4, salt).len(), 18 + 72);
    assert_eq!(hash_request(&"x".repeat(72), 4, salt).len(), 18 + 72);
    assert_eq!(hash_request(&"x".repeat(71), 4, salt).len(), 18 + 71);
    assert_eq!(verify_request(&long, HASH).unwrap().len(), 3 + 60 + 72);
    // The first 72 bytes are the ones that go, even through a character.
    let wide = "é".repeat(40);
    assert_eq!(&hash_request(&wide, 4, salt)[18..], &wide.as_bytes()[..72]);
}

#[test]
fn a_verify_request_is_2_the_length_of_the_hash_the_hash_and_the_password() {
    let request = verify_request("secret", HASH).unwrap();
    assert_eq!(request[0], 2);
    assert_eq!(request[1..3], [60, 0]);
    assert_eq!(&request[3..63], HASH.as_bytes());
    assert_eq!(&request[63..], b"secret");
}

#[test]
fn a_hash_longer_than_a_length_of_two_bytes_is_not_sent() {
    assert_eq!(verify_request("p", &"a".repeat(65_536)), None);
    assert!(verify_request("p", &"a".repeat(65_535)).is_some());
}

#[test]
fn the_text_answered_is_the_answer() {
    assert_eq!(
        answer(Ok(Payload::text("$2b$04$x"))),
        Ok("$2b$04$x".to_owned())
    );
}

#[test]
fn a_cancelled_call_is_not_a_failure_and_anything_else_is_one() {
    assert_eq!(answer(Err(WorkerError::Cancelled)), Err(Failure::Cancelled));
    for error in [
        WorkerError::Unsupported,
        WorkerError::TimedOut,
        WorkerError::Handler("Cost 17 is too slow".to_owned()),
        WorkerError::Failed("trap".to_owned()),
        WorkerError::Browser {
            call: "worker",
            message: String::new(),
        },
    ] {
        assert_eq!(
            answer(Err(error.clone())),
            Err(Failure::Failed),
            "{error:?}"
        );
    }
    assert_eq!(answer(Ok(Payload::bytes([1]))), Err(Failure::Failed));
}

#[test]
fn a_hash_with_a_character_outside_ascii_does_not_match_and_asks_no_worker() {
    let hash = format!("$2b$04${}", "é".repeat(53));
    let verified = ready(verify("password".to_owned(), hash)).unwrap();
    assert!(!verified.matched);
}

#[test]
fn with_no_browser_a_hash_and_a_verify_fail() {
    // The host has no random source and no worker.
    assert_eq!(ready(hash("p".to_owned(), 4)), Err(Failure::Failed));
    assert_eq!(
        ready(verify("p".to_owned(), HASH.to_owned())),
        Err(Failure::Failed)
    );
}

fn secs(seconds: u64) -> std::time::Duration {
    std::time::Duration::from_secs(seconds)
}

/// The time shown starts when the worker says it is ready, not at the call
/// (#858): a worker that has to be spawned and its wasm fetched does that first.
#[test]
fn the_time_starts_when_the_worker_is_ready_not_at_the_call() {
    let watch = Stopwatch::begun_at(secs(10));
    watch.mark(secs(13));
    assert_eq!(watch.elapsed_at(secs(14)), secs(1));
}

#[test]
fn the_first_word_that_the_worker_is_ready_counts() {
    let watch = Stopwatch::begun_at(secs(10));
    watch.mark(secs(13));
    watch.mark(secs(20));
    assert_eq!(watch.elapsed_at(secs(21)), secs(8));
}

/// A call that has not heard from the worker counts from the call, and a clock
/// that went back is no negative time.
#[test]
fn a_worker_that_says_nothing_is_timed_from_the_call() {
    let watch = Stopwatch::begun_at(secs(10));
    assert_eq!(watch.elapsed_at(secs(14)), secs(4));
    assert_eq!(watch.elapsed_at(secs(3)), secs(0));
}
