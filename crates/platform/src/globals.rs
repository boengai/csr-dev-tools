//! The globals every wasm32 call starts from.

use crate::Error;

pub(crate) fn window() -> Result<web_sys::Window, Error> {
    web_sys::window().ok_or(Error::Unsupported)
}

pub(crate) fn document() -> Result<web_sys::Document, Error> {
    window()?.document().ok_or(Error::Unsupported)
}

/// `window.crypto`. web-sys types it as always there, so a page without one
/// would be called through `undefined` and throw, as `navigator.clipboard` would.
pub(crate) fn crypto() -> Result<web_sys::Crypto, Error> {
    use wasm_bindgen::JsCast;
    let window: wasm_bindgen::JsValue = window()?.into();
    js_sys::Reflect::get(&window, &"crypto".into())
        .ok()
        .and_then(|crypto| crypto.dyn_into().ok())
        .ok_or(Error::Unsupported)
}
