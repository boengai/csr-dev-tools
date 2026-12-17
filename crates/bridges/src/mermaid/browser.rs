//! The binding to the Mermaid bridge's export.

use js_sys::Promise;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::Rendered;
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    /// A promise of a [`Drawn`], which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn render(this: &Module, code: &str) -> Promise;

    /// The bridge's `Rendered`.
    type Drawn;

    #[wasm_bindgen(method, getter, js_name = diagramType)]
    fn diagram_type(this: &Drawn) -> String;

    #[wasm_bindgen(method, getter, js_name = hiddenMathLabels)]
    fn hidden_math_labels(this: &Drawn) -> u32;

    #[wasm_bindgen(method, getter)]
    fn svg(this: &Drawn) -> String;
}

pub(super) async fn render(url: &str, code: &str) -> Result<Rendered, BridgeError> {
    let module: Module = load(url).await?.unchecked_into();
    let drawn: Drawn = module
        .render(code)
        .await
        .map_err(|thrown: JsValue| BridgeError::Engine(message(&thrown)))?
        .unchecked_into();
    Ok(Rendered {
        diagram_type: drawn.diagram_type(),
        hidden_math_labels: drawn.hidden_math_labels(),
        svg: drawn.svg(),
    })
}
