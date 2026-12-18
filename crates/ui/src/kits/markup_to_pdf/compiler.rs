//! The Typst worker, as the pipeline drives it.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::time::Duration;

use platform::worker::{CallOptions, Payload, WorkerBridge, WorkerError};
use platform::workers::WorkerPackage;

/// How long a compile may take, `main`'s limit.
const TIME_LIMIT: Duration = Duration::from_secs(60);

pub(super) type Answer = Pin<Box<dyn Future<Output = Result<Payload, WorkerError>>>>;

/// The end of a worker's load.
pub(super) type Ready = Pin<Box<dyn Future<Output = Result<(), WorkerError>>>>;

/// The worker's bridge, or a test's stand-in for it.
pub(super) trait Compiler {
    /// Starts the worker if there is none, and ends once it has loaded, with no
    /// compile run. A source is chosen after this, so that one replaced while the
    /// worker loads is never sent to it (#929).
    fn ready(&self) -> Ready;

    /// Sends `markdown`. `started` is called when the compile itself begins,
    /// which is after the worker has loaded.
    fn compile(&self, markdown: String, started: Box<dyn Fn()>) -> Answer;

    /// Ends the worker, and with it the compile it is running.
    fn stop(&self);
}

impl Compiler for WorkerBridge {
    /// Blank Markdown is answered at once, with no compile, once the wasm has loaded.
    fn ready(&self) -> Ready {
        let options = CallOptions::new().timeout(TIME_LIMIT);
        let call = self.call(Payload::text(String::new()), options);
        Box::pin(async move { call.await.map(drop) })
    }

    fn compile(&self, markdown: String, started: Box<dyn Fn()>) -> Answer {
        let options = CallOptions::new()
            .timeout(TIME_LIMIT)
            .on_progress(move |_| started());
        Box::pin(self.call(Payload::text(markdown), options))
    }

    fn stop(&self) {
        self.cancel();
    }
}

/// A bridge of this Tool's own, so that ending its compile ends no other
/// Tool's. The worker is spawned at the first call, and ends with the bridge.
pub(super) fn typst() -> Rc<dyn Compiler> {
    Rc::new(WorkerBridge::new(WorkerPackage::Typst))
}
