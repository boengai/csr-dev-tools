//! The rules of a run: `main`'s `src/utils/regex-runner.spec.ts` cases, under
//! their names, and what its pipeline adds.

use std::time::Duration;

use platform::worker::{Payload, WorkerError};

use super::engine::{Fake, ready};
use crate::run::{INVALID, TIMED_OUT, TIMEOUT, reading, supersede};
use crate::session::{Edit, Session, edited, start};

const ONE: &str = r#"[{"fullMatch":"a","groups":[],"index":0,"namedGroups":null}]"#;

/// A session with a pattern and a text typed, and the ticket of its run.
fn typed(engine: &Fake, pattern: &str, text: &str) -> (Session, u64) {
    let mut session = Session::default();
    edited(&mut session, engine, Edit::Text(text.to_owned()));
    let ticket = edited(&mut session, engine, Edit::Pattern(pattern.to_owned())).unwrap();
    (session, ticket)
}

#[test]
fn returns_matches_computed_in_the_worker() {
    let engine = Fake::default();
    let (mut session, ticket) = typed(&engine, "a", "aa");
    let running = start(&session, &engine, ticket).unwrap();
    assert_eq!(engine.log(), [logic_regex::request("a", "g", "aa")]);
    assert!(session.pending);
    engine.matches(ONE);
    session.finish(ticket, ready(running).unwrap());
    assert!(!session.pending);
    assert_eq!(session.found.unwrap().matches.len(), 1);
}

/// A pattern or a text of whitespace is sent to the worker as typed (#885): not
/// trimmed on its way, and not left unsent.
#[test]
fn whitespace_reaches_the_worker_as_typed() {
    for (pattern, text) in [
        (" ", "a b"),
        ("\\s+", " \n "),
        (" ", " "),
        ("\t", "\u{a0}\t"),
    ] {
        let engine = Fake::default();
        let (session, ticket) = typed(&engine, pattern, text);
        assert!(start(&session, &engine, ticket).is_some(), "{pattern:?}");
        assert_eq!(
            engine.log(),
            [logic_regex::request(pattern, "g", text)],
            "{pattern:?} {text:?}"
        );
    }
}

#[test]
fn times_out_a_runaway_pattern_and_recovers_on_the_next_call() {
    assert_eq!(TIMEOUT, Duration::from_millis(2000));
    let engine = Fake::default();
    let (mut session, ticket) = typed(&engine, "(a+)+$", "aaaa!");
    let running = start(&session, &engine, ticket).unwrap();
    engine.answer(Err(WorkerError::TimedOut));
    session.finish(ticket, ready(running).unwrap());
    assert_eq!(session.error.as_deref(), Some(TIMED_OUT));
    assert_eq!(
        TIMED_OUT,
        "Pattern timed out (possible catastrophic backtracking)"
    );
    assert!(!session.pending && session.found.is_none());

    let next = edited(&mut session, &engine, Edit::Pattern("a".to_owned())).unwrap();
    let running = start(&session, &engine, next).unwrap();
    engine.matches(ONE);
    session.finish(next, ready(running).unwrap());
    assert!(session.error.is_none() && session.found.is_some());
    // The timed-out worker was the bridge's to terminate: nothing was left to.
    assert!(!engine.log().contains(&"cancel".to_owned()));
}

#[test]
fn cancels_a_still_running_previous_call_so_the_latest_pattern_does_not_queue_behind_it() {
    let engine = Fake::default();
    let (mut session, first) = typed(&engine, "(a+)+$", "aaaa!");
    let stale = start(&session, &engine, first).unwrap();

    // At the keystroke, and not only once the next run starts.
    let second = edited(&mut session, &engine, Edit::Pattern("a".to_owned())).unwrap();
    assert_eq!(engine.log().last().map(String::as_str), Some("cancel"));
    assert!(ready(stale).unwrap().is_none());

    let running = start(&session, &engine, second).unwrap();
    engine.matches(ONE);
    session.finish(second, ready(running).unwrap());
    assert!(session.error.is_none());
    assert_eq!(session.found.unwrap().matches.len(), 1);
}

#[test]
fn a_run_still_going_is_stopped_before_another_is_sent() {
    let engine = Fake::default();
    let (session, ticket) = typed(&engine, "a", "aa");
    let first = start(&session, &engine, ticket).unwrap();
    let second = start(&session, &engine, ticket).unwrap();
    let log = engine.log();
    assert_eq!(log.len(), 3);
    assert_eq!(log.get(1).map(String::as_str), Some("cancel"));
    assert!(ready(first).unwrap().is_none());
    assert!(ready(second).is_none());
}

#[test]
fn terminates_a_runaway_pattern_as_soon_as_a_field_is_cleared() {
    let engine = Fake::default();
    let (mut session, ticket) = typed(&engine, "(a+)+$", "aaaa!");
    let running = start(&session, &engine, ticket).unwrap();
    assert_eq!(
        edited(&mut session, &engine, Edit::Text(String::new())),
        None
    );
    assert_eq!(engine.log().last().map(String::as_str), Some("cancel"));
    assert!(ready(running).unwrap().is_none());
    assert!(!session.pending && session.error.is_none());
}

#[test]
fn nothing_is_cancelled_when_nothing_runs() {
    let engine = Fake::default();
    supersede(&engine);
    let (_, _) = typed(&engine, "a", "aa");
    assert_eq!(engine.log(), Vec::<String>::new());
}

#[test]
fn an_earlier_edit_s_pause_sends_nothing() {
    let engine = Fake::default();
    let (mut session, first) = typed(&engine, "a", "aa");
    edited(&mut session, &engine, Edit::Pattern("ab".to_owned()));
    assert!(start(&session, &engine, first).is_none());
    assert_eq!(engine.log(), Vec::<String>::new());
}

#[test]
fn the_pattern_s_error_is_said_in_the_browser_s_words() {
    let json = r#"{"capped":false,"error":"Invalid regular expression: /(/g: Unterminated group","matches":[]}"#;
    assert_eq!(
        reading(Ok(Payload::text(json))),
        Some(Err(
            "Invalid regular expression: /(/g: Unterminated group".to_owned()
        ))
    );
}

#[test]
fn a_failure_is_said_and_a_cancel_is_not() {
    let said = |reply| reading(reply).and_then(Result::err);
    assert_eq!(reading(Err(WorkerError::Cancelled)), None);
    assert_eq!(
        said(Err(WorkerError::Handler("bad request".to_owned()))).as_deref(),
        Some("bad request")
    );
    assert_eq!(
        said(Err(WorkerError::Failed("it threw".to_owned()))).as_deref(),
        Some("Worker failed: it threw")
    );
    for reply in [
        Err(WorkerError::Handler(String::new())),
        Ok(Payload::bytes([1])),
        Ok(Payload::text("not a result")),
        Ok(Payload::text(r#"{"capped":false,"error":"","matches":[]}"#)),
    ] {
        assert_eq!(said(reply).as_deref(), Some(INVALID));
    }
}

#[test]
fn with_no_browser_the_bridge_has_nothing_pending_and_a_run_fails() {
    let engine = crate::run::engine();
    let (session, ticket) = typed(&Fake::default(), "a", "aa");
    supersede(&engine);
    crate::run::Engine::cancel(&engine);
    let running = start(&session, &engine, ticket).unwrap();
    assert!(ready(running).unwrap().unwrap().is_err());
}
