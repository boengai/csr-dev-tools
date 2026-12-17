//! What a [`Host`] is and what it reports: the browser's `Worker` and
//! `setTimeout` in [`super::super::web`], a recording stand-in in the native
//! tests.

use std::rc::Rc;
use std::time::Duration;

use crate::Error;
use crate::worker::Payload;

/// What the worker said about one call.
pub(in crate::worker) enum Reply {
    Result(Payload),
    Error(String),
    Progress(f64),
    /// A reply that is not a message of the protocol, for example a result that is
    /// neither text nor bytes. The call fails, so it cannot hang.
    Malformed(String),
}

pub(in crate::worker) enum Event {
    Message {
        id: u32,
        reply: Reply,
    },
    /// The worker's `error` or `messageerror` event: it failed to load, threw,
    /// or sent something that could not be deserialized.
    Failure(String),
}

/// Where a worker's events go. The first argument is the generation of the
/// worker they came from, so a late event of a dropped worker is ignored.
pub(in crate::worker) type Sink = Rc<dyn Fn(u64, Event)>;

pub(in crate::worker) trait Host: 'static {
    type Worker;
    /// Dropping it before it fires cancels it.
    type Timer;

    fn spawn(&self, generation: u64, sink: Sink) -> Result<Self::Worker, Error>;
    /// Sends one request. The bytes of a [`Payload::Bytes`] are the worker's to keep.
    fn post(&self, worker: &Self::Worker, id: u32, payload: Payload) -> Result<(), Error>;
    /// Stops the worker for good, whatever it is running.
    fn terminate(&self, worker: Self::Worker);
    fn timer(&self, after: Duration, fire: Box<dyn FnOnce()>) -> Result<Self::Timer, Error>;
}

/// A message's `id` as a call's, if it is one: a whole number a call can have.
/// (Compared by bits, so `NaN`, a fraction or a number past `u32` is none.)
pub(in crate::worker) fn id_from_number(number: f64) -> Option<u32> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "`as` saturates, and the round trip below rejects what it changed"
    )]
    let id = number as u32;
    (f64::from(id).to_bits() == number.to_bits()).then_some(id)
}
