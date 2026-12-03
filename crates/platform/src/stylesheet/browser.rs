//! The browser's half: `new CSSStyleSheet()`, `document.adoptedStyleSheets`
//! and the CSSOM calls that fill the sheet.

use js_sys::{Array, Reflect};
use wasm_bindgen::JsCast;

use super::Keyframes;
use crate::Error;

/// The sheet and the document it is adopted by.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Adopted {
    sheet: web_sys::CssStyleSheet,
}

impl Adopted {
    pub(super) fn adopt() -> Result<Self, Error> {
        let document = supported_document()?;
        let sheet = web_sys::CssStyleSheet::new().map_err(Error::thrown("new CSSStyleSheet"))?;
        let adopted = Array::from(&document.adopted_style_sheets());
        adopted.push(&sheet);
        document.set_adopted_style_sheets(&adopted);
        Ok(Self { sheet })
    }

    pub(super) fn set_keyframes(&self, rules: &[Keyframes]) -> Result<(), Error> {
        let built = self.rebuild(rules);
        if built.is_err() {
            // Never hold half of what was asked.
            drop(self.sheet.replace_sync(""));
        }
        built
    }

    fn rebuild(&self, rules: &[Keyframes]) -> Result<(), Error> {
        self.sheet
            .replace_sync("")
            .map_err(Error::thrown("CSSStyleSheet.replaceSync"))?;
        for keyframes in rules {
            let at = self.rule_count()?;
            self.sheet
                .insert_rule_with_index(&keyframes.rule_text(), at)
                .map_err(Error::thrown("CSSStyleSheet.insertRule"))?;
            let rule = self
                .sheet
                .css_rules()
                .map_err(Error::thrown("CSSStyleSheet.cssRules"))?
                .item(at)
                .and_then(|rule| rule.dyn_into::<web_sys::CssKeyframesRule>().ok())
                .ok_or(Error::WrongElement {
                    expected: "a CSSKeyframesRule",
                })?;
            for frame in &keyframes.frames {
                rule.append_rule(&frame.rule_text());
                let frames = rule.css_rules();
                let added = frames
                    .length()
                    .checked_sub(1)
                    .and_then(|last| frames.item(last))
                    .and_then(|added| added.dyn_into::<web_sys::CssKeyframeRule>().ok())
                    .ok_or(Error::WrongElement {
                        expected: "a CSSKeyframeRule",
                    })?;
                let style = added.style();
                for declaration in &frame.declarations {
                    style
                        .set_property(&declaration.property, &declaration.value)
                        .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))?;
                }
            }
        }
        Ok(())
    }

    fn rule_count(&self) -> Result<u32, Error> {
        Ok(self
            .sheet
            .css_rules()
            .map_err(Error::thrown("CSSStyleSheet.cssRules"))?
            .length())
    }
}

impl Drop for Adopted {
    fn drop(&mut self) {
        // Nothing to report to: the Tool is already gone.
        drop(release(&self.sheet));
    }
}

/// Takes `sheet` out of the document's adopted sheets, and leaves the others.
fn release(sheet: &web_sys::CssStyleSheet) -> Result<(), Error> {
    let document = supported_document()?;
    let mine: wasm_bindgen::JsValue = sheet.clone().into();
    let kept = Array::from(&document.adopted_style_sheets()).filter(&mut |item, _, _| item != mine);
    document.set_adopted_style_sheets(&kept);
    Ok(())
}

/// The document, when this browser can build a stylesheet and adopt it.
fn supported_document() -> Result<web_sys::Document, Error> {
    let window = crate::globals::window()?;
    let document = crate::globals::document()?;
    let has = |target: &wasm_bindgen::JsValue, key: &str| {
        Reflect::has(target, &key.into()).unwrap_or(false)
    };
    if has(&window, "CSSStyleSheet") && has(&document, "adoptedStyleSheets") {
        Ok(document)
    } else {
        Err(Error::Unsupported)
    }
}
