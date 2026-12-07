//! The browser's half: `handle`, which the entry module calls.

use js_sys::{Uint8Array, WebAssembly};
use logic_bg_removal::Size;
use wasm_bindgen::prelude::*;

use crate::request::{self, REPLY_HEADER};

mod canvas;
mod model;
mod remove;

#[wasm_bindgen]
extern "C" {
    /// The `progress(number)` function the entry gives `handle`.
    pub type Progress;

    #[wasm_bindgen(method, js_name = call)]
    fn call(this: &Progress, this_arg: &JsValue, percent: f64);

    /// A `Uint8Array`, for the one constructor js-sys does not have: from a length,
    /// catching the `RangeError` the engine throws when it has no room.
    #[wasm_bindgen(js_name = Uint8Array)]
    type NewBytes;

    #[wasm_bindgen(catch, constructor, js_class = "Uint8Array")]
    fn new(length: u32) -> Result<NewBytes, JsValue>;
}

/// Removes the background of one image (`request.rs` has the bytes).
#[wasm_bindgen]
pub async fn handle(payload: Vec<u8>, progress: Progress) -> Result<Uint8Array, JsError> {
    let request = request::parse(&payload)
        .ok_or_else(|| JsError::new("Malformed background-removal request"))?;
    model::load(request.model_url, |percent| {
        progress.call(&JsValue::NULL, percent);
    })
    .await?;
    let reply = remove::background(request.image, request.mime_type).await?;
    Ok(reply)
}

/// A reply: the header, then `size`'s pixels, which `remove` fills in place so
/// that the full image is never in wasm memory.
fn reply_for(size: Size) -> Result<Uint8Array, JsError> {
    let length = size
        .area()
        .checked_mul(4)
        .and_then(|pixels| pixels.checked_add(REPLY_HEADER))
        .and_then(|length| u32::try_from(length).ok())
        .ok_or_else(|| JsError::new("The image is too large"))?;
    NewBytes::new(length)
        .map(JsCast::unchecked_into)
        .map_err(|e| thrown(&e))
}

/// The size of this worker's wasm memory in bytes.
fn memory_bytes() -> usize {
    let memory: WebAssembly::Memory = wasm_bindgen::memory().unchecked_into();
    let buffer: js_sys::ArrayBuffer = memory.buffer().unchecked_into();
    buffer.byte_length() as usize
}

/// What a browser call threw, with its own text.
fn thrown(value: &JsValue) -> JsError {
    JsError::new(&message(value))
}

fn message(value: &JsValue) -> String {
    value
        .dyn_ref::<js_sys::Error>()
        .map(|error| String::from(error.message()))
        .or_else(|| {
            value
                .dyn_ref::<web_sys::DomException>()
                .map(web_sys::DomException::message)
        })
        .unwrap_or_else(|| format!("{value:?}"))
}
