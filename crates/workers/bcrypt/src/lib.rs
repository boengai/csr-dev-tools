//! The bcrypt worker (ADR-0033 §4, ADR-0040): `logic-bcrypt` behind the one
//! function every worker package exports, `handle(payload, progress)`, which the
//! generated `entry.js` calls for each request the worker bridge posts
//! (`platform::worker`). `scripts/dioxus/build-workers.ts` builds this crate
//! into `worker-bcrypt-dxh<hash>/` and ships it as a folder asset.
//!
//! The payload is bytes and the answer is text, as [`request`] lays out. A
//! refusal is a thrown error, which the entry sends as the call's `error`. The
//! hashing is one synchronous run, so there is nothing to report part-way and
//! the only progress is `0`, sent when the run starts: that is after the wasm
//! has loaded, and the one run is as long as the cost makes it. A cancel is the
//! bridge terminating the worker, which is the only way to stop it.

use wasm_bindgen::prelude::*;

mod request;

#[wasm_bindgen]
extern "C" {
    /// The `progress(number)` function the entry gives `handle`.
    pub type Progress;

    #[wasm_bindgen(method, js_name = call)]
    fn call(this: &Progress, this_arg: &JsValue, fraction: f64);
}

/// Hashes or verifies one request (`request.rs` has the bytes), and answers with text.
#[wasm_bindgen]
pub fn handle(payload: &[u8], progress: &Progress) -> Result<String, JsError> {
    request::answer(payload, || progress.call(&JsValue::NULL, 0.0))
        .map_err(|refusal| JsError::new(&refusal))
}
