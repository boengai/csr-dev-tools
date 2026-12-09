//! The calls to the JSON Schema worker, as its PR lays them out
//! (`crates/workers/json-schema/src/request.rs`): bytes in, text out. A request
//! is the length of the data in bytes (four, little-endian), the data as UTF-8,
//! then the schema as UTF-8 to the end. The answer is the data indented, or the
//! refusal the status slot shows, which the worker throws as the call's error.
//!
//! A call has a deadline, and one nobody waits for any more is stopped by
//! terminating the worker: the engine cannot be interrupted, and a call whose
//! reply is dropped would leave it running, with the next call waiting behind it
//! until its own deadline (#725).

use std::future::Future;
use std::time::Duration;

use platform::worker::{CallOptions, Payload, WorkerBridge, WorkerError};
use platform::workers::WorkerPackage;

/// How long a check may take before the worker is terminated. `logic-json-schema`
/// refuses what it counts as more than a few seconds of work, so a check that
/// takes this long is one its count missed, or a page too slow for what it counted.
/// The time runs from the call, so it takes in the worker's first load.
pub(crate) const DEADLINE: Duration = Duration::from_secs(10);

/// What a check that took longer says, in the words of the logic's own refusal of
/// work it counted.
pub(crate) const TIMED_OUT: &str = "This schema and data took longer than 10 seconds to check, and the check was stopped: shorten the data, or the schema's $refs";
/// What a worker that failed says: it did not load, or ran out of stack or memory,
/// which a schema nested or recursive enough can do.
pub(crate) const FAILED: &str = "The check stopped before it finished: the worker could not load, or this schema and data ask for more than this page has";
/// What a check that was stopped from outside says. Nothing reads it: it is the
/// answer to a check that is no longer wanted.
pub(crate) const STOPPED: &str = "The check was stopped";
/// A request too large for its length to be written.
pub(crate) const TOO_LARGE: &str = "The JSON is too large to validate here";

/// What of the worker bridge the Tool uses, so that a test can stand in for the
/// browser.
pub(crate) trait Engine {
    /// A call's reply, which is on its way as soon as it is asked for.
    type Reply: Future<Output = Result<Payload, WorkerError>> + 'static;

    fn call(&self, request: Vec<u8>, deadline: Duration) -> Self::Reply;
    fn cancel(&self);
    fn has_pending(&self) -> bool;
}

impl Engine for WorkerBridge {
    type Reply = platform::worker::Call;

    fn call(&self, request: Vec<u8>, deadline: Duration) -> Self::Reply {
        WorkerBridge::call(
            self,
            Payload::bytes(request),
            CallOptions::new().timeout(deadline),
        )
    }

    fn cancel(&self) {
        WorkerBridge::cancel(self);
    }

    fn has_pending(&self) -> bool {
        WorkerBridge::has_pending(self)
    }
}

/// The bridge to the one worker the page keeps for JSON Schema.
fn engine() -> WorkerBridge {
    WorkerBridge::shared(WorkerPackage::JsonSchema)
}

/// The request for `data` under `schema`, unless its length cannot be written.
pub(crate) fn request(data: &str, schema: &str) -> Option<Vec<u8>> {
    let length = u32::try_from(data.len()).ok()?;
    let mut request = Vec::with_capacity(4 + data.len() + schema.len());
    request.extend_from_slice(&length.to_le_bytes());
    request.extend_from_slice(data.as_bytes());
    request.extend_from_slice(schema.as_bytes());
    Some(request)
}

/// What a reply came to: the text the worker answered, or what the status slot
/// says. A refusal of the worker's own is its words, as the logic words it.
pub(crate) fn reading(reply: Result<Payload, WorkerError>) -> Result<String, String> {
    match reply {
        Ok(Payload::Text(text)) => Ok(text),
        Ok(Payload::Bytes(_)) | Err(WorkerError::Failed(_)) => Err(FAILED.to_owned()),
        Err(WorkerError::Handler(refusal)) => Err(refusal),
        Err(WorkerError::TimedOut) => Err(TIMED_OUT.to_owned()),
        Err(WorkerError::Cancelled) => Err(STOPPED.to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// Stops the call it was made for, unless it ended: dropped with the future that
/// waits for the call, it terminates the worker, so that a check nobody wants
/// any more does not go on.
struct Waiting<'a, E: Engine> {
    engine: &'a E,
    ended: bool,
}

impl<E: Engine> Drop for Waiting<'_, E> {
    fn drop(&mut self) {
        if !self.ended && self.engine.has_pending() {
            self.engine.cancel();
        }
    }
}

/// Checks `data` under `schema` in the worker `engine` stands for, within
/// [`DEADLINE`]. The call is sent when the future is first polled, and stopped if
/// the future is dropped before it ends.
pub(crate) async fn check<E: Engine>(
    engine: E,
    data: String,
    schema: String,
) -> Result<String, String> {
    let request = request(&data, &schema).ok_or_else(|| TOO_LARGE.to_owned())?;
    drop((data, schema));
    // Pinned before the guard, so that a drop runs the guard first: the call
    // forgets itself, and its deadline with it, when it drops, and after that
    // the worker has nothing pending to stop.
    let mut reply = std::pin::pin!(engine.call(request, DEADLINE));
    let mut waiting = Waiting {
        engine: &engine,
        ended: false,
    };
    let reply = reply.as_mut().await;
    waiting.ended = true;
    reading(reply)
}

/// [`check`] in the page's worker.
pub(crate) fn validate(
    data: String,
    schema: String,
) -> impl Future<Output = Result<String, String>> {
    check(engine(), data, schema)
}
