//! The browser's half: `attachShadow`, `adoptedStyleSheets` and `innerHTML`,
//! made through `js_sys::Reflect` (`crate::reflect` says why).

use js_sys::{Array, Object};
use wasm_bindgen::JsValue;

use crate::reflect::{call, call_with, get, new_sheet, set};
use crate::{ElementRef, Error};

/// The shadow root of an element.
#[derive(Debug)]
pub(super) struct Root {
    root: JsValue,
}

impl Root {
    pub(super) fn attach(host: &ElementRef, rules: &str) -> Result<Self, Error> {
        // The sheet first: a browser that cannot build one leaves the element as
        // it was, and not with a root that holds nothing.
        let sheet = new_sheet()?;
        call(&sheet, "replaceSync", &[rules], "CSSStyleSheet.replaceSync")?;
        let host: &JsValue = host.element().as_ref();
        let existing = get(host, "shadowRoot", "Element.shadowRoot")?;
        let root = if existing.is_object() {
            existing
        } else {
            let init = Object::new();
            set(&init, "mode", &"open".into())?;
            let arguments = Array::of1(&init);
            call_with(host, "attachShadow", &arguments, "Element.attachShadow")?
        };
        set(&root, "adoptedStyleSheets", &Array::of1(&sheet))?;
        Ok(Self { root })
    }

    pub(super) fn set_html(&self, html: &str) -> Result<(), Error> {
        set(&self.root, "innerHTML", &html.into())
    }
}
