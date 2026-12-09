//! The JSON Schema worker (ADR-0033 §1, ADR-0040, #725): `logic-json-schema`'s
//! `check` behind the one function every worker package exports,
//! `handle(payload, progress)`, which the generated `entry.js` calls for each
//! request the worker bridge posts (`platform::worker`).
//! `scripts/dioxus/build-workers.ts` builds this crate into
//! `worker-json-schema-dxh<hash>/` and ships it as a folder asset.
//!
//! The reason for a worker is the deadline. The engine cannot be interrupted, and
//! `logic-json-schema` only estimates the work a request asks for before it runs
//! it, so a schema that escapes the estimate would hold the page's thread for as
//! long as it likes. In a worker the page stops waiting at its own deadline and
//! terminates this worker, which is the only way to stop a synchronous job
//! (`platform::worker::CallOptions::timeout`).
//!
//! The payload is bytes and the answer is text, as [`request`] lays out. What
//! `check` refuses with, a document that is not JSON or a list of violations, is
//! a thrown error, which the entry sends as the call's `error`: it is the Tool's
//! status, not a fault of the worker. A trap, such as the stack running out, ends
//! the worker. There is nothing to report part-way, so `progress` is not used.

use wasm_bindgen::prelude::*;

mod request;

/// Validates one request (`request.rs` has the bytes), and answers with the data
/// as `check` writes it, or throws what `check` refuses with.
#[wasm_bindgen]
pub fn handle(payload: &[u8], _progress: &JsValue) -> Result<String, JsError> {
    request::answer(payload).map_err(|refusal| JsError::new(&refusal))
}
