//! What goes over the bridge: a request's and a reply's [`Payload`], the ways
//! a call can end without one ([`WorkerError`]), and how a call behaves
//! ([`CallOptions`]).

use std::rc::Rc;
use std::time::Duration;

use crate::Error;

/// What a request or a reply carries: text, or bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Text(String),
    Bytes(Vec<u8>),
}

impl Payload {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    pub fn bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self::Bytes(bytes.into())
    }
}

/// Why a call did not return a [`Payload`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerError {
    /// There is no browser to spawn a worker in: the host target.
    Unsupported,
    /// [`WorkerBridge::cancel`](super::WorkerBridge::cancel) ended the call, or the bridge was dropped.
    Cancelled,
    /// The call's `timeout` ran out. The worker was terminated.
    TimedOut,
    /// The worker answered `{ id, error }`: its handler failed. The worker is fine.
    Handler(String),
    /// The worker failed: it did not load, threw, or sent a message the bridge
    /// could not read. It was dropped, and the next call spawns a new one.
    Failed(String),
    /// The browser threw while starting the worker or sending the request.
    Browser { call: &'static str, message: String },
}

impl From<Error> for WorkerError {
    fn from(error: Error) -> Self {
        match error {
            Error::Unsupported => Self::Unsupported,
            Error::WrongElement { expected } => Self::Browser {
                call: "worker",
                message: format!("expected {expected}"),
            },
            Error::Browser { call, message } => Self::Browser { call, message },
        }
    }
}

impl std::fmt::Display for WorkerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("no browser to start a worker in"),
            Self::Cancelled => f.write_str("Worker call cancelled"),
            Self::TimedOut => f.write_str("Worker call timed out"),
            Self::Handler(message) => f.write_str(message),
            Self::Failed(message) if message.is_empty() => f.write_str("Worker failed"),
            Self::Failed(message) => write!(f, "Worker failed: {message}"),
            Self::Browser { call, message } => write!(f, "{call} threw: {message}"),
        }
    }
}

impl std::error::Error for WorkerError {}

/// How one call behaves.
#[derive(Clone, Default)]
pub struct CallOptions {
    pub(super) timeout: Option<Duration>,
    pub(super) on_progress: Option<Rc<dyn Fn(f64)>>,
}

impl CallOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ends the call, and every other call in flight, with
    /// [`WorkerError::TimedOut`] if the worker has not replied by then, and
    /// terminates it. The time runs from the call, not from the worker's start,
    /// as on `main`. A time above `i32::MAX` milliseconds is cut to it.
    #[must_use]
    pub fn timeout(mut self, after: Duration) -> Self {
        self.timeout = Some(after);
        self
    }

    /// Called with each `{ id, progress }` the worker sends for this call, before
    /// its result, and not after it. The callback lives as long as the call, so
    /// one that owns a [`WorkerBridge`](super::WorkerBridge) keeps its own bridge
    /// alive until the call ends: a worker that stops replying, with no `timeout`,
    /// then holds the bridge and the call for good. Reach the bridge by a handle
    /// the page already keeps, such as [`WorkerBridge::shared`](super::WorkerBridge::shared).
    #[must_use]
    pub fn on_progress(mut self, callback: impl Fn(f64) + 'static) -> Self {
        self.on_progress = Some(Rc::new(callback));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platform_error_is_a_worker_error_of_the_same_kind() {
        assert_eq!(
            WorkerError::from(Error::Unsupported),
            WorkerError::Unsupported
        );
        assert_eq!(
            WorkerError::from(Error::Browser {
                call: "new Worker",
                message: "SecurityError".into()
            }),
            WorkerError::Browser {
                call: "new Worker",
                message: "SecurityError".into()
            }
        );
        assert_eq!(
            WorkerError::from(Error::WrongElement {
                expected: "a <dialog>"
            }),
            WorkerError::Browser {
                call: "worker",
                message: "expected a <dialog>".into()
            }
        );
    }

    #[test]
    fn each_error_says_what_happened() {
        let said = |error: WorkerError| error.to_string();
        assert_eq!(
            said(WorkerError::Unsupported),
            "no browser to start a worker in"
        );
        assert_eq!(said(WorkerError::Cancelled), "Worker call cancelled");
        assert_eq!(said(WorkerError::TimedOut), "Worker call timed out");
        assert_eq!(
            said(WorkerError::Handler("bad pattern".into())),
            "bad pattern"
        );
        assert_eq!(said(WorkerError::Failed(String::new())), "Worker failed");
        assert_eq!(
            said(WorkerError::Failed("it threw".into())),
            "Worker failed: it threw"
        );
        assert_eq!(
            said(WorkerError::Browser {
                call: "new Worker",
                message: "SecurityError".into()
            }),
            "new Worker threw: SecurityError"
        );
    }

    #[test]
    fn a_payload_is_built_from_text_or_bytes() {
        assert_eq!(Payload::text("a"), Payload::Text("a".into()));
        assert_eq!(Payload::text(String::from("a")), Payload::Text("a".into()));
        assert_eq!(Payload::bytes([1, 2]), Payload::Bytes(vec![1, 2]));
        assert_eq!(Payload::bytes(vec![3]), Payload::Bytes(vec![3]));
    }

    #[test]
    fn options_hold_a_timeout_and_a_progress_callback() {
        let none = CallOptions::new();
        assert!(none.timeout.is_none() && none.on_progress.is_none());
        let some = CallOptions::new()
            .timeout(Duration::from_millis(5))
            .on_progress(|_| {});
        assert_eq!(some.timeout, Some(Duration::from_millis(5)));
        assert!(some.on_progress.is_some());
    }
}
