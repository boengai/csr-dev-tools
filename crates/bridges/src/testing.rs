//! What the facades' host tests share.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// The host never waits on a browser, so one poll finishes a facade call.
pub(crate) fn now<T>(call: impl Future<Output = T>) -> Option<T> {
    match pin!(call).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}
