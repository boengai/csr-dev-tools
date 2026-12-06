//! The bridge against a real module worker, in a browser (docs/quality/gates.md
//! → "Browser tests"). No package ships yet, so the worker is a stand-in made
//! from a blob: its source is below, and it speaks the protocol of
//! [`crate::worker`]. `entry.js` of a real package takes its place when the
//! first one ships.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use js_sys::Array;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{Blob, BlobPropertyBag, Url};

mod beacon;

use super::{CallOptions, Payload, WorkerBridge, WorkerError};

wasm_bindgen_test_configure!(run_in_browser);

/// The worker. A request's text is `<what to do>:<argument>`; bytes are
/// answered reversed. `spin` never answers, as a runaway job never does, and
/// `beacon` has a live worker call out on a channel 300 ms later.
const WORKER: &str = r"
const born = String(Math.random());
const post = (message, transfer = []) => postMessage(message, transfer);
onmessage = ({ data: { id, payload } }) => {
  if (payload instanceof Uint8Array) {
    const reversed = payload.slice().reverse();
    return post({ id, result: reversed }, [reversed.buffer]);
  }
  const [what, argument = ''] = payload.split(':');
  switch (what) {
    case 'upper': return post({ id, result: argument.toUpperCase() });
    case 'born': return post({ id, result: born });
    case 'fail': return post({ id, error: argument });
    case 'progress':
      post({ id, progress: 0.25 });
      post({ id, progress: 'not a number' });
      post({ id, progress: 0.75 });
      return post({ id, result: 'done' });
    case 'later': return setTimeout(() => post({ id, result: argument }), Number(argument));
    case 'beacon': return setTimeout(() => new BroadcastChannel(argument).postMessage('alive'), 300);
    case 'spin': for (;;) {}
    case 'throw': return setTimeout(() => { throw new Error('crash'); });
    case 'number': return post({ id, result: 42 });
    case 'noerror': return post({ id, error: 42 });
    case 'bare': return post({ id });
    case 'noise':
      post(null);
      post('text');
      post({ result: 'no id' });
      post({ id: 'x', result: 'text id' });
      post({ id: 1.5, result: 'fraction' });
      return post({ id, result: 'after the noise' });
  }
};
";

fn blob_url(source: &str) -> String {
    let parts = Array::of1(&source.into());
    let options = BlobPropertyBag::new();
    options.set_type("text/javascript");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options);
    blob.ok()
        .and_then(|blob| Url::create_object_url_with_blob(&blob).ok())
        .unwrap_or_default()
}

fn bridge() -> WorkerBridge {
    WorkerBridge::from_entry_url(blob_url(WORKER))
}

/// A bound so that a call that hangs fails the test instead of ending it.
fn within() -> CallOptions {
    CallOptions::new().timeout(Duration::from_secs(20))
}

async fn say(bridge: &WorkerBridge, request: &str) -> Result<Payload, WorkerError> {
    bridge.call(Payload::text(request), within()).await
}

fn text(text: &str) -> Payload {
    Payload::text(text)
}

#[wasm_bindgen_test]
async fn text_and_bytes_make_the_round_trip() {
    let bridge = bridge();
    assert_eq!(say(&bridge, "upper:abc").await, Ok(text("ABC")));
    let bytes = bridge.call(Payload::bytes([1, 2, 3]), within()).await;
    assert_eq!(bytes, Ok(Payload::bytes([3, 2, 1])));
    let big: Vec<u8> = (0..1_048_576_u32).map(|n| n.to_le_bytes()[0]).collect();
    let reversed = bridge.call(Payload::Bytes(big.clone()), within()).await;
    assert_eq!(
        reversed,
        Ok(Payload::Bytes(big.into_iter().rev().collect()))
    );
    assert!(!bridge.has_pending());
}

#[wasm_bindgen_test]
async fn calls_in_flight_are_matched_by_id_whatever_their_order() {
    let bridge = bridge();
    let slow = bridge.call(Payload::text("later:80"), within());
    let fast = bridge.call(Payload::text("upper:fast"), within());
    assert!(bridge.has_pending());
    assert_eq!(fast.await, Ok(text("FAST")));
    assert_eq!(slow.await, Ok(text("80")));
}

#[wasm_bindgen_test]
async fn a_worker_is_started_by_a_call_and_reused() {
    let bridge = bridge();
    let first = say(&bridge, "born").await;
    assert_eq!(say(&bridge, "born").await, first);
    assert!(matches!(first, Ok(Payload::Text(_))));
}

#[wasm_bindgen_test]
async fn an_error_reply_ends_its_call_and_the_worker_goes_on() {
    let bridge = bridge();
    let born = say(&bridge, "born").await;
    assert_eq!(
        say(&bridge, "fail:boom").await,
        Err(WorkerError::Handler("boom".into()))
    );
    assert_eq!(say(&bridge, "born").await, born);
}

#[wasm_bindgen_test]
async fn progress_reaches_its_call_before_the_result() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let options = within().on_progress(move |n| sink.borrow_mut().push(n));
    let reply = bridge().call(Payload::text("progress"), options).await;
    assert_eq!(reply, Ok(text("done")));
    // The worker also sent a progress that is not a number, which is ignored.
    assert_eq!(*seen.borrow(), [0.25, 0.75]);
}

#[wasm_bindgen_test]
async fn cancel_terminates_a_runaway_worker_and_the_next_call_gets_a_new_one() {
    let bridge = bridge();
    let born = say(&bridge, "born").await;
    let runaway = bridge.call(Payload::text("spin"), within());
    let other = bridge.call(Payload::text("later:60000"), within());
    bridge.cancel();
    assert_eq!(runaway.await, Err(WorkerError::Cancelled));
    assert_eq!(other.await, Err(WorkerError::Cancelled));
    assert!(!bridge.has_pending());
    // The spinning worker never answers again: this one is another.
    let fresh = say(&bridge, "born").await;
    assert!(fresh.is_ok());
    assert_ne!(fresh, born);
}

#[wasm_bindgen_test]
async fn a_timeout_ends_every_call_in_flight_and_terminates_the_worker() {
    let bridge = bridge();
    let born = say(&bridge, "born").await;
    let other = bridge.call(Payload::text("later:60000"), within());
    let runaway = bridge.call(
        Payload::text("spin"),
        CallOptions::new().timeout(Duration::from_millis(100)),
    );
    assert_eq!(runaway.await, Err(WorkerError::TimedOut));
    assert_eq!(other.await, Err(WorkerError::TimedOut));
    let fresh = say(&bridge, "born").await;
    assert!(fresh.is_ok());
    assert_ne!(fresh, born);
}

#[wasm_bindgen_test]
async fn a_call_that_ends_in_time_is_not_timed_out_later() {
    let bridge = bridge();
    let quick = CallOptions::new().timeout(Duration::from_millis(150));
    assert_eq!(
        bridge.call(Payload::text("upper:ok"), quick).await,
        Ok(text("OK"))
    );
    let born = say(&bridge, "born").await;
    wait(300).await;
    // Its timer was cleared: the worker was not terminated.
    assert_eq!(say(&bridge, "born").await, born);
}

#[wasm_bindgen_test]
async fn a_worker_that_throws_fails_its_calls_and_is_replaced() {
    let bridge = bridge();
    let born = say(&bridge, "born").await;
    let crash = bridge.call(Payload::text("throw"), within());
    let other = bridge.call(Payload::text("later:60000"), within());
    let failed = crash.await;
    assert!(
        matches!(&failed, Err(WorkerError::Failed(message)) if message.contains("crash")),
        "{failed:?}"
    );
    assert_eq!(other.await, failed);
    let fresh = say(&bridge, "born").await;
    assert!(fresh.is_ok());
    assert_ne!(fresh, born);
}

#[wasm_bindgen_test]
async fn a_worker_whose_script_does_not_load_fails_the_call_and_does_not_hang() {
    let bridge = WorkerBridge::from_entry_url("/no-such-worker/entry.js".to_owned());
    let reply = say(&bridge, "born").await;
    assert!(matches!(reply, Err(WorkerError::Failed(_))), "{reply:?}");
    assert!(!bridge.has_pending());
}

#[wasm_bindgen_test]
async fn a_reply_that_is_not_text_or_bytes_ends_its_call() {
    let bridge = bridge();
    for request in ["number", "noerror", "bare"] {
        let reply = say(&bridge, request).await;
        assert!(
            matches!(reply, Err(WorkerError::Failed(_))),
            "{request}: {reply:?}"
        );
    }
    assert!(say(&bridge, "born").await.is_ok());
}

#[wasm_bindgen_test]
async fn messages_that_are_no_reply_to_a_call_are_ignored() {
    let reply = say(&bridge(), "noise").await;
    assert_eq!(reply, Ok(text("after the noise")));
}

#[wasm_bindgen_test]
async fn a_dropped_call_is_forgotten_and_its_late_reply_ignored() {
    let bridge = bridge();
    let born = say(&bridge, "born").await;
    drop(bridge.call(Payload::text("later:50"), within()));
    assert!(!bridge.has_pending());
    wait(200).await;
    assert_eq!(say(&bridge, "born").await, born);
}

#[wasm_bindgen_test]
async fn dropping_the_bridge_ends_its_calls_and_terminates_the_worker() {
    let bridge = bridge();
    let runaway = bridge.call(Payload::text("spin"), within());
    drop(bridge);
    assert_eq!(runaway.await, Err(WorkerError::Cancelled));
}

/// Waits `milliseconds`, by asking a worker of its own to answer then.
async fn wait(milliseconds: u32) {
    let reply = say(&bridge(), &format!("later:{milliseconds}")).await;
    assert_eq!(reply, Ok(text(&milliseconds.to_string())));
}
