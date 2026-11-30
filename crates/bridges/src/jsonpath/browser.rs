//! The binding to the `jsonpath-plus` bridge's export.

use js_sys::Array;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::Match;
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    #[wasm_bindgen(method, catch)]
    fn evaluate(this: &Module, json_text: &str, path: &str) -> Result<Array, JsValue>;

    /// The bridge's `Match`.
    type Found;

    #[wasm_bindgen(method, getter)]
    fn path(this: &Found) -> String;

    #[wasm_bindgen(method, getter, js_name = valueJson)]
    fn value_json(this: &Found) -> Option<String>;
}

pub(super) async fn evaluate(
    url: &str,
    json_text: &str,
    path: &str,
) -> Result<Vec<Match>, BridgeError> {
    let module: Module = load(url).await?.unchecked_into();
    let found = module
        .evaluate(json_text, path)
        .map_err(|thrown| BridgeError::Engine(message(&thrown)))?;
    Ok(found
        .iter()
        .map(|item| {
            let item: Found = item.unchecked_into();
            Match {
                path: item.path(),
                value_json: item.value_json(),
            }
        })
        .collect())
}
