//! The background-removal worker (ADR-0033 and its tract amendment, ADR-0040):
//! `MODNet` on tract behind the one function every worker package exports,
//! `handle(payload, progress)`, which the generated `entry.js` calls for each
//! request the worker bridge posts (`platform::worker`), one at a time.
//! `scripts/dioxus/build-workers.ts` builds this crate into
//! `worker-bg-removal-dxh<hash>/` and ships it as a folder asset.
//!
//! The payload and the answer are bytes, which [`request`] lays out. For each
//! request the worker:
//!
//! 1. loads the model from the URL in the request, once: from Cache Storage, or
//!    from the network and then stored there ([`model`]). While it downloads,
//!    `progress` is the percentage received, as `main`'s was. The download has a
//!    deadline ([`deadline`]): no bytes for 30 seconds, or 5 minutes in all, end
//!    it with a refusal, and the next request asks again;
//! 2. decodes the image, runs the model and puts the mask over the image as its
//!    alpha, with both resizes on a canvas as `main`'s transformers.js does
//!    them (`remove`);
//! 3. answers with the pixels, and says whether its memory grew so far that the
//!    caller should drop it.
//!
//! # Differences from `main` (`DIFFERENCES`)
//!
//! The pixels are `main`'s to within one step of alpha (the two engines order
//! their float sums differently). On purpose:
//!
//! - an input longer than 3,104 pixels on a side after `main`'s resize (an image
//!   wider than about 6:1) is scaled down to it, so its mask differs;
//! - an image too large for a canvas is an error, where `main` can return a
//!   blank one;
//! - the model is the page's own file under the app's origin, in this worker's
//!   cache, and `main`'s `transformers-cache` is deleted once it is stored;
//! - progress is reported only for a download, not for a cached model;
//! - the model's download has a deadline, where `main`'s waits for good;
//! - the reply can ask for the worker to be dropped;
//! - requests run one at a time.
//!
//! A refusal is a thrown error, which the entry sends as the call's `error`. A
//! trap, such as memory running out, ends the worker. A cancel is the bridge
//! terminating the worker, which is the only way to stop the inference.

#[cfg(any(target_arch = "wasm32", test))]
mod deadline;
#[cfg(any(target_arch = "wasm32", test))]
mod request;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{Progress, handle};
