//! The binding to the `DOMPurify` bridge's exports.

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::Pass;
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    #[wasm_bindgen(method, catch, js_name = sanitizeMarkup)]
    fn sanitize_markup(this: &Module, markup: &str) -> Result<String, JsValue>;

    #[wasm_bindgen(method, catch, js_name = sanitizeSvg)]
    fn sanitize_svg(this: &Module, source: &str) -> Result<String, JsValue>;

    #[wasm_bindgen(method, catch, js_name = sanitizeDiagram)]
    fn sanitize_diagram(this: &Module, svg: &str) -> Result<String, JsValue>;

    #[wasm_bindgen(method, catch, js_name = sanitizeTypstPage)]
    fn sanitize_typst_page(this: &Module, svg: &str) -> Result<String, JsValue>;
}

/// Loads the bridge at `url` and runs one of its passes over `markup`.
pub(super) async fn sanitize(url: &str, markup: &str, pass: Pass) -> Result<String, BridgeError> {
    let module: Module = load(url).await?.unchecked_into();
    let sanitized = match pass {
        Pass::Markup => module.sanitize_markup(markup),
        Pass::Svg => module.sanitize_svg(markup),
        Pass::Diagram => module.sanitize_diagram(markup),
        Pass::TypstPage => module.sanitize_typst_page(markup),
    };
    sanitized.map_err(|thrown| BridgeError::Engine(message(&thrown)))
}
