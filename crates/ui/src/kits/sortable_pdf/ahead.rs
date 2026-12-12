//! Runs two reads at once and hands their results over in the order the reads
//! were given, so that the second file of a pick is opened while the first is
//! drawn, and the pages still come in the order picked.

use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::task::Poll;

/// The reads under way or waiting to be handed over, at most. Each holds one
/// file's bytes and one pdf.js worker, so a pick of any size holds two of each.
/// `main` reads every file of a pick at once, and adds the pages in the order
/// the reads end (#867).
const AT_ONCE: usize = 2;

enum Read<F: Future> {
    Reading(Pin<Box<F>>),
    Done(F::Output),
}

/// Runs `reads`, [`AT_ONCE`] at a time, and gives each result to `deliver` in
/// the order of `reads`. Dropping the future drops the reads that are under way.
pub(super) async fn in_order<F: Future>(
    reads: impl IntoIterator<Item = F>,
    mut deliver: impl FnMut(F::Output),
) {
    let mut waiting = reads.into_iter();
    let mut started = VecDeque::with_capacity(AT_ONCE);
    poll_fn(move |context| {
        loop {
            let room = AT_ONCE - started.len();
            started.extend(
                waiting
                    .by_ref()
                    .take(room)
                    .map(|read| Read::Reading(Box::pin(read))),
            );
            for read in &mut started {
                if let Read::Reading(future) = read
                    && let Poll::Ready(output) = future.as_mut().poll(context)
                {
                    *read = Read::Done(output);
                }
            }
            match started.pop_front() {
                Some(Read::Done(output)) => deliver(output),
                Some(reading) => {
                    started.push_front(reading);
                    return Poll::Pending;
                }
                None => return Poll::Ready(()),
            }
        }
    })
    .await;
}
