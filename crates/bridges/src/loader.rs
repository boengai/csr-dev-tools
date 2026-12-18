//! Loads a bridge through the loader shim (`js/loader.js`), which imports
//! each URL once and forgets an import that failed.

use js_sys::Promise;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::BridgeError;

#[wasm_bindgen(module = "/js/loader.js")]
extern "C" {
    #[wasm_bindgen(js_name = load)]
    fn import_once(url: &str) -> Promise;

    /// Starts the downloads and waits for none.
    #[wasm_bindgen(js_name = warm)]
    fn start_downloads(url: &str, file: &str);
}

/// Starts downloading the bridge module at `url` and its other `file`, for a
/// user who is about to need them. A failure is left for [`load`] to meet.
pub(crate) fn warm(url: &str, file: &str) {
    start_downloads(url, file);
}

/// The bridge module at `url`.
pub(crate) async fn load(url: &str) -> Result<JsValue, BridgeError> {
    import_once(url)
        .await
        .map_err(|thrown| BridgeError::Load(message(&thrown)))
}

/// What a thrown value says: an `Error`'s message, or the value itself.
pub(crate) fn message(thrown: &JsValue) -> String {
    use wasm_bindgen::JsCast;
    match thrown.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.message()),
        None => thrown.as_string().unwrap_or_else(|| format!("{thrown:?}")),
    }
}
