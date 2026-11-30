//! The binding to the `CodeMirror` bridge's exports.

use js_sys::{Object, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::{Entry, Options};
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    #[wasm_bindgen(method, catch)]
    fn mount(
        this: &Module,
        parent_id: &str,
        options: &Object,
        on_change: &Closure<dyn FnMut(String)>,
    ) -> Result<View, JsValue>;

    /// The bridge's `Editor`.
    type View;

    #[wasm_bindgen(method, catch)]
    fn update(this: &View, changes: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = setValue)]
    fn set_value(this: &View, doc: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn destroy(this: &View) -> Result<(), JsValue>;
}

fn engine(thrown: &JsValue) -> BridgeError {
    BridgeError::Engine(message(thrown))
}

fn object(entries: &[(&str, Entry<'_>)]) -> Result<Object, BridgeError> {
    let object = Object::new();
    for (name, entry) in entries {
        let value = match entry {
            Entry::Text(text) => JsValue::from_str(text),
            Entry::Flag(flag) => JsValue::from_bool(*flag),
        };
        Reflect::set(&object, &JsValue::from_str(name), &value)
            .map_err(|thrown| engine(&thrown))?;
    }
    Ok(object)
}

/// A mounted editor, and the callback it holds. Dropping it destroys it.
pub(super) struct Mounted {
    view: View,
    /// The editor calls it until it is destroyed.
    _on_change: Closure<dyn FnMut(String)>,
}

impl Mounted {
    pub(super) async fn new(
        url: &str,
        parent_id: &str,
        options: &Options,
        on_change: impl FnMut(String) + 'static,
    ) -> Result<Self, BridgeError> {
        let module: Module = load(url).await?.unchecked_into();
        let on_change = Closure::<dyn FnMut(String)>::new(on_change);
        let view = module
            .mount(parent_id, &object(&options.entries())?, &on_change)
            .map_err(|thrown| engine(&thrown))?;
        Ok(Self {
            view,
            _on_change: on_change,
        })
    }

    pub(super) fn update(&self, options: &Options) -> Result<(), BridgeError> {
        self.view
            .update(&object(&options.changes())?)
            .map_err(|thrown| engine(&thrown))
    }

    pub(super) fn set_value(&self, doc: &str) -> Result<(), BridgeError> {
        self.view.set_value(doc).map_err(|thrown| engine(&thrown))
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        // A drop has nowhere to report to, and CodeMirror's destroy does not throw.
        drop(self.view.destroy());
    }
}
