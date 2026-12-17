//! The `js_sys::Reflect` calls that `stylesheet` and `shadow` make, instead of
//! typed `web-sys` bindings: the typed `CssStyleSheet`, `ShadowRoot` and rule
//! features add code to the main wasm module of every page whether or not a
//! Tool uses them (+251 B measured for the first, against ceilings that leave
//! 46 B), and this layer should cost a page only what the Tool that calls it
//! links.

use js_sys::{Array, Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use crate::Error;

pub(crate) fn get(target: &JsValue, key: &str, call: &'static str) -> Result<JsValue, Error> {
    Reflect::get(target, &key.into()).map_err(Error::thrown(call))
}

pub(crate) fn set(target: &JsValue, key: &str, value: &JsValue) -> Result<(), Error> {
    Reflect::set(target, &key.into(), value)
        .map(drop)
        .map_err(Error::thrown("Reflect.set"))
}

/// `target.method(...arguments)`, each argument a string.
pub(crate) fn call(
    target: &JsValue,
    method: &str,
    arguments: &[&str],
    name: &'static str,
) -> Result<JsValue, Error> {
    let arguments: Array = arguments
        .iter()
        .map(|text| JsValue::from_str(text))
        .collect();
    call_with(target, method, &arguments, name)
}

/// `target.method(...arguments)`.
pub(crate) fn call_with(
    target: &JsValue,
    method: &str,
    arguments: &Array,
    name: &'static str,
) -> Result<JsValue, Error> {
    let function: Function = get(target, method, name)?
        .dyn_into()
        .map_err(|_| Error::Unsupported)?;
    function
        .apply(target, arguments)
        .map_err(Error::thrown(name))
}

/// `new CSSStyleSheet()`, in a browser that has constructable stylesheets.
pub(crate) fn new_sheet() -> Result<JsValue, Error> {
    let window: JsValue = crate::globals::window()?.into();
    let constructor: Function = get(&window, "CSSStyleSheet", "Window.CSSStyleSheet")?
        .dyn_into()
        .map_err(|_| Error::Unsupported)?;
    Reflect::construct(&constructor, &Array::new()).map_err(Error::thrown("new CSSStyleSheet"))
}
