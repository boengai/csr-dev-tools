//! The browser's half: `new CSSStyleSheet()`, `document.adoptedStyleSheets`
//! and the CSSOM calls that fill the sheet.
//!
//! They are made through `js_sys::Reflect`, not through typed `web-sys`
//! bindings: the `CssStyleSheet`, `CssRule` and keyframe features of `web-sys`
//! add code to the main wasm module of every page whether or not a Tool uses
//! them (+251 B measured, against ceilings that leave 46 B), and this layer
//! should cost a page only what the Tool that calls it links.

use js_sys::{Array, Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use super::Keyframes;
use crate::Error;

/// The sheet the document adopted.
#[derive(Debug)]
pub(super) struct Adopted {
    sheet: JsValue,
}

impl Adopted {
    pub(super) fn adopt() -> Result<Self, Error> {
        let document = supported_document()?;
        let window: JsValue = crate::globals::window()?.into();
        let constructor: Function = get(&window, "CSSStyleSheet", "Window.CSSStyleSheet")?
            .dyn_into()
            .map_err(|_| Error::Unsupported)?;
        let sheet = Reflect::construct(&constructor, &Array::new())
            .map_err(Error::thrown("new CSSStyleSheet"))?;
        let adopted = copy_of(&get(
            &document,
            "adoptedStyleSheets",
            "Document.adoptedStyleSheets",
        )?);
        adopted.push(&sheet);
        set(&document, "adoptedStyleSheets", &adopted)?;
        Ok(Self { sheet })
    }

    pub(super) fn set_keyframes(&self, rules: &[Keyframes]) -> Result<(), Error> {
        let built = self.rebuild(rules);
        if built.is_err() {
            // Never hold half of what was asked.
            drop(call(
                &self.sheet,
                "replaceSync",
                &[""],
                "CSSStyleSheet.replaceSync",
            ));
        }
        built
    }

    fn rebuild(&self, rules: &[Keyframes]) -> Result<(), Error> {
        call(
            &self.sheet,
            "replaceSync",
            &[""],
            "CSSStyleSheet.replaceSync",
        )?;
        for keyframes in rules {
            let list = get(&self.sheet, "cssRules", "CSSStyleSheet.cssRules")?;
            let at = length(&list)?;
            call(
                &self.sheet,
                "insertRule",
                &[&keyframes.rule_text(), &at.to_string()],
                "CSSStyleSheet.insertRule",
            )?;
            let rule = item(&get(&self.sheet, "cssRules", "CSSStyleSheet.cssRules")?, at)?;
            for frame in &keyframes.frames {
                call(
                    &rule,
                    "appendRule",
                    &[&frame.rule_text()],
                    "CSSKeyframesRule.appendRule",
                )?;
                let frames = get(&rule, "cssRules", "CSSKeyframesRule.cssRules")?;
                let added = item(&frames, length(&frames)?.saturating_sub(1))?;
                let style = get(&added, "style", "CSSKeyframeRule.style")?;
                for declaration in &frame.declarations {
                    call(
                        &style,
                        "setProperty",
                        &[&declaration.property, &declaration.value],
                        "CSSStyleDeclaration.setProperty",
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Adopted {
    fn drop(&mut self) {
        // Nothing to report to: the Tool is already gone.
        drop(release(&self.sheet));
    }
}

/// Takes `sheet` out of the document's adopted sheets, and leaves the others.
fn release(sheet: &JsValue) -> Result<(), Error> {
    let document = supported_document()?;
    let current = copy_of(&get(
        &document,
        "adoptedStyleSheets",
        "Document.adoptedStyleSheets",
    )?);
    let kept = current.filter(&mut |held, _, _| held != *sheet);
    set(&document, "adoptedStyleSheets", &kept)
}

/// The document, when this browser can build a stylesheet and adopt it.
fn supported_document() -> Result<JsValue, Error> {
    let window: JsValue = crate::globals::window()?.into();
    let document: JsValue = crate::globals::document()?.into();
    let has = |target: &JsValue, key: &str| Reflect::has(target, &key.into()).unwrap_or(false);
    if has(&window, "CSSStyleSheet") && has(&document, "adoptedStyleSheets") {
        Ok(document)
    } else {
        Err(Error::Unsupported)
    }
}

fn get(target: &JsValue, key: &str, call: &'static str) -> Result<JsValue, Error> {
    Reflect::get(target, &key.into()).map_err(Error::thrown(call))
}

fn set(target: &JsValue, key: &str, value: &JsValue) -> Result<(), Error> {
    Reflect::set(target, &key.into(), value)
        .map(drop)
        .map_err(Error::thrown("Reflect.set"))
}

/// `target.method(...arguments)`, each argument a string.
fn call(
    target: &JsValue,
    method: &str,
    arguments: &[&str],
    name: &'static str,
) -> Result<JsValue, Error> {
    let function: Function = get(target, method, name)?
        .dyn_into()
        .map_err(|_| Error::Unsupported)?;
    let arguments: Array = arguments
        .iter()
        .map(|text| JsValue::from_str(text))
        .collect();
    function
        .apply(target, &arguments)
        .map_err(Error::thrown(name))
}

/// `Array.from(value)`: a copy, which is what `adoptedStyleSheets` is set from.
fn copy_of(value: &JsValue) -> Array {
    Array::from(value)
}

/// A `CSSRuleList`'s `length`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a rule list's length is a whole number from 0 up"
)]
fn length(list: &JsValue) -> Result<u32, Error> {
    let length = get(list, "length", "CSSRuleList.length")?;
    length.as_f64().map(|n| n as u32).ok_or(Error::Unsupported)
}

/// A `CSSRuleList`'s rule at `index`.
fn item(list: &JsValue, index: u32) -> Result<JsValue, Error> {
    let function: Function = get(list, "item", "CSSRuleList.item")?
        .dyn_into()
        .map_err(|_| Error::Unsupported)?;
    function
        .call1(list, &JsValue::from(index))
        .map_err(Error::thrown("CSSRuleList.item"))
}
