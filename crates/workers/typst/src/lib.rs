//! The Typst PDF compile worker (ADR-0033 §4, ADR-0040): `logic-pdf` behind the
//! one function every worker package exports, `handle(payload, progress)`, which
//! the generated `entry.js` calls for each request the worker bridge posts
//! (`platform::worker`). `scripts/dioxus/build-workers.ts` builds this crate
//! into `worker-typst-dxh<hash>/` and ships it as a folder asset. The fonts are
//! inside the wasm (`logic-pdf`), so the worker fetches nothing else.
//!
//! The payload is the Markdown as text; HTML to PDF turns its HTML into Markdown
//! before it calls. The answer is bytes, laid out as [`request`] says: the page
//! SVGs for the preview, then the PDF. A refusal is a thrown error, which the
//! entry sends as the call's `error`. A compile is one synchronous run, so the
//! only progress is `0`, sent when the run starts, which is after the wasm has
//! loaded. A cancel, and a time limit, is the bridge terminating the worker,
//! which is the only way to stop a compile.
//!
//! A document nested a few hundred marks deep runs the stack out inside Typst.
//! That is no refusal: the wasm is left half-written, so the entry lets the
//! error escape, and the call ends as `WorkerError::Failed` with a new worker
//! for the next one.

use wasm_bindgen::prelude::*;

mod request;

#[wasm_bindgen]
extern "C" {
    /// The `progress(number)` function the entry gives `handle`.
    pub type Progress;

    #[wasm_bindgen(method, js_name = call)]
    fn call(this: &Progress, this_arg: &JsValue, fraction: f64);
}

/// Compiles one Markdown document into its page SVGs and PDF (`request.rs` has
/// the bytes).
#[wasm_bindgen]
pub fn handle(markdown: &str, progress: &Progress) -> Result<Vec<u8>, JsError> {
    request::answer(markdown, || progress.call(&JsValue::NULL, 0.0))
        .map_err(|refusal| JsError::new(&refusal))
}
