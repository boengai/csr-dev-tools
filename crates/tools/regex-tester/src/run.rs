//! The calls to the regex worker, with `main`'s rules (`regex-runner.ts`): a
//! run has two seconds, the latest wins, and a run nobody waits for any more
//! is stopped by terminating the worker.

use std::future::Future;
use std::time::Duration;

use logic_regex::Answer;
use platform::worker::{Call, CallOptions, Payload, WorkerBridge, WorkerError};
use platform::workers::WorkerPackage;

/// How long a run may take, `main`'s `REGEX_TIMEOUT_MS`.
pub(crate) const TIMEOUT: Duration = Duration::from_millis(2000);
/// What a run that took longer says, `main`'s `REGEX_TIMEOUT_MESSAGE`.
pub(crate) const TIMED_OUT: &str = "Pattern timed out (possible catastrophic backtracking)";
/// What a failure with no words of its own says, `main`'s `errorFallback`.
pub(crate) const INVALID: &str = "Invalid regex";

/// What of the worker bridge the Tool uses, so that a test can stand in for
/// the browser.
pub(crate) trait Engine {
    /// A run's reply, which is on its way as soon as it is asked for.
    type Reply: Future<Output = Result<Payload, WorkerError>> + 'static;

    fn has_pending(&self) -> bool;
    fn cancel(&self);
    fn call(&self, request: String) -> Self::Reply;
}

impl Engine for WorkerBridge {
    type Reply = Call;

    fn has_pending(&self) -> bool {
        WorkerBridge::has_pending(self)
    }

    fn cancel(&self) {
        WorkerBridge::cancel(self);
    }

    fn call(&self, request: String) -> Call {
        let options = CallOptions::new().timeout(TIMEOUT);
        WorkerBridge::call(self, Payload::text(request), options)
    }
}

/// The bridge to the one worker the page keeps for regular expressions.
pub(crate) fn engine() -> WorkerBridge {
    WorkerBridge::shared(WorkerPackage::Regex)
}

/// Stops a run that is in flight. Dropping its reply would not: the worker
/// would go on backtracking, and the next pattern would wait behind it and
/// time out too.
pub(crate) fn supersede(engine: &impl Engine) {
    if engine.has_pending() {
        engine.cancel();
    }
}

/// What a run came to: the matches, or what the status slot says.
pub(crate) type Reading = Result<Answer, String>;

fn said(message: String) -> Reading {
    Err(if message.is_empty() {
        INVALID.to_owned()
    } else {
        message
    })
}

/// A reply read. `None` is a run that was stopped, which says nothing.
pub(crate) fn reading(reply: Result<Payload, WorkerError>) -> Option<Reading> {
    Some(match reply {
        Ok(Payload::Text(json)) => match logic_regex::read(&json) {
            Some(Answer {
                error: Some(error), ..
            }) => said(error),
            Some(answer) => Ok(answer),
            None => said(String::new()),
        },
        Ok(Payload::Bytes(_)) => said(String::new()),
        Err(WorkerError::Cancelled) => return None,
        Err(WorkerError::TimedOut) => said(TIMED_OUT.to_owned()),
        Err(error) => said(error.to_string()),
    })
}
