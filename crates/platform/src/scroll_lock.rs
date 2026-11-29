//! Locking page scroll while a modal is open (ADR-0034 §3).
//!
//! The lock sets `overflow: hidden` on `<html>` through the CSSOM, which
//! the CSP allows (ADR-0034 §11). The root element always controls the
//! viewport; `<body>`'s overflow reaches it only while `<html>` has none.
//! No scrollbar gap is made up for: `#root` fills the viewport with
//! `overflow: hidden`, so the page has no scrollbar.

use crate::Error;

/// Page scroll stays locked while any `ScrollLock` is alive. Two modals
/// may overlap, one leaving as the next opens, so the locks are counted and
/// the last one dropped unlocks.
#[must_use = "dropping a ScrollLock unlocks at once"]
pub struct ScrollLock {
    _private: (),
}

impl ScrollLock {
    /// Locks page scroll, or joins the lock another modal already holds.
    pub fn acquire() -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            let held = root_overflow::LOCKS_HELD.get();
            if held == 0 {
                root_overflow::lock()?;
            }
            root_overflow::LOCKS_HELD.set(held + 1);
            Ok(Self { _private: () })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::Unsupported)
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for ScrollLock {
    fn drop(&mut self) {
        let held = root_overflow::LOCKS_HELD.get().saturating_sub(1);
        root_overflow::LOCKS_HELD.set(held);
        if held == 0 {
            // Nothing to report to: the modal is already gone.
            drop(root_overflow::unlock());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod root_overflow {
    use std::cell::{Cell, RefCell};

    use crate::Error;

    /// What is saved before the first lock, each with its priority: the
    /// shorthand holds a `var()` value, which the longhands read as empty;
    /// the longhands hold a value set on one axis only, which the shorthand
    /// reads as empty.
    const SAVED: [&str; 3] = ["overflow", "overflow-x", "overflow-y"];

    /// The inline value and priority of each of [`SAVED`].
    type Saved = [(String, String); 3];

    thread_local! {
        pub(super) static LOCKS_HELD: Cell<u32> = const { Cell::new(0) };
        static OVERFLOW_BEFORE: RefCell<Saved> = RefCell::new(Default::default());
    }

    fn root_style() -> Result<web_sys::CssStyleDeclaration, Error> {
        use wasm_bindgen::JsCast;
        crate::globals::document()?
            .document_element()
            .and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok())
            .map(|root| root.style())
            .ok_or(Error::Unsupported)
    }

    fn set(
        style: &web_sys::CssStyleDeclaration,
        property: &str,
        value: &str,
        priority: &str,
    ) -> Result<(), Error> {
        style
            .set_property_with_priority(property, value, priority)
            .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))
    }

    pub(super) fn lock() -> Result<(), Error> {
        let style = root_style()?;
        let mut before = Saved::default();
        for (property, saved) in SAVED.iter().zip(&mut before) {
            let value = style
                .get_property_value(property)
                .map_err(Error::thrown("CSSStyleDeclaration.getPropertyValue"))?;
            *saved = (value, style.get_property_priority(property));
        }
        // Inline `!important` beats any stylesheet rule, `!important` or not.
        set(&style, "overflow", "hidden", "important")?;
        OVERFLOW_BEFORE.replace(before);
        Ok(())
    }

    pub(super) fn unlock() -> Result<(), Error> {
        let style = root_style()?;
        let [shorthand, longhands @ ..] = OVERFLOW_BEFORE.take();
        style
            .remove_property("overflow")
            .map_err(Error::thrown("CSSStyleDeclaration.removeProperty"))?;
        if !shorthand.0.is_empty() {
            return set(&style, "overflow", &shorthand.0, &shorthand.1);
        }
        for (property, (value, priority)) in SAVED[1..].iter().zip(&longhands) {
            if !value.is_empty() {
                set(&style, property, value, priority)?;
            }
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_lock_is_unsupported_on_the_host() {
        assert!(ScrollLock::acquire().is_err_and(|e| e == Error::Unsupported));
    }
}
