//! #929: a source replaced while the worker loads is never sent to it.

use platform::worker::WorkerError;

use super::super::document::FAILED;
use super::mounted::Mounted;
use super::stand_in::reply;

#[test]
fn while_the_worker_loads_only_the_latest_source_is_sent_once_it_has() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("ab");
    tool.type_source("abc");
    // One load, no call, and nothing has been stopped.
    assert_eq!(tool.worker.loads(), 1);
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.worker.stops.get(), 0);
    assert_eq!(tool.shown(), (vec![], 0, None, true));
    tool.worker.loaded(0, Ok(()));
    tool.settle();
    // The latest only, and it is the first call: nothing old is compiled first.
    assert_eq!(tool.worker.markdowns(), ["md abc"]);
    tool.answer(0, Ok(reply(1, b"C")));
    assert_eq!(tool.shown(), (b"C".to_vec(), 1, None, false));
    // The worker has loaded: the next source is sent at once, with no new load.
    tool.type_source("d");
    assert_eq!(tool.worker.markdowns(), ["md abc", "md d"]);
    assert_eq!(tool.worker.loads(), 1);
}

#[test]
fn a_source_cleared_while_the_worker_loads_is_never_sent() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("  ");
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    tool.worker.loaded(0, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    // The worker is there all the same: the next source is sent with no new load.
    tool.type_source("b");
    assert_eq!(tool.worker.markdowns(), ["md b"]);
    assert_eq!(tool.worker.loads(), 1);
}

#[test]
fn a_worker_that_fails_to_load_is_the_error_of_the_latest_source_and_is_loaded_again() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("b");
    tool.worker
        .loaded(0, Err(WorkerError::Failed(String::new())));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.shown(), (vec![], 0, Some(FAILED.to_owned()), false));
    tool.type_source("c");
    assert_eq!(tool.worker.loads(), 2);
    tool.worker.loaded(1, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), ["md c"]);
}

#[test]
fn a_worker_ended_for_a_new_source_is_loaded_again_and_gets_the_latest_only() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.worker.start(0);
    tool.worker.load_slowly();
    tool.type_source("b");
    // `a`'s compile and its worker are ended, and a new worker loads.
    assert_eq!(tool.worker.stops.get(), 1);
    assert_eq!(tool.worker.loads(), 2);
    tool.type_source("c");
    tool.type_source("d");
    assert_eq!(tool.worker.markdowns(), ["md a"]);
    tool.worker.loaded(1, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), ["md a", "md d"]);
    tool.answer(1, Ok(reply(1, b"D")));
    assert_eq!(tool.shown(), (b"D".to_vec(), 1, None, false));
}
