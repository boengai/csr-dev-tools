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

    /// The longhands are saved one by one: the `overflow` shorthand reads
    /// empty when only one axis is set, and carries no `!important`.
    const LONGHANDS: [&str; 2] = ["overflow-x", "overflow-y"];

    /// A longhand's inline value and priority before the first lock.
    type Saved = [(String, String); 2];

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

    pub(super) fn lock() -> Result<(), Error> {
        let style = root_style()?;
        let mut before = Saved::default();
        for (property, saved) in LONGHANDS.iter().zip(&mut before) {
            let value = style
                .get_property_value(property)
                .map_err(Error::thrown("CSSStyleDeclaration.getPropertyValue"))?;
            *saved = (value, style.get_property_priority(property));
        }
        style
            .set_property("overflow", "hidden")
            .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))?;
        OVERFLOW_BEFORE.replace(before);
        Ok(())
    }

    pub(super) fn unlock() -> Result<(), Error> {
        let style = root_style()?;
        let before = OVERFLOW_BEFORE.take();
        for (property, (value, priority)) in LONGHANDS.iter().zip(&before) {
            if value.is_empty() {
                style
                    .remove_property(property)
                    .map_err(Error::thrown("CSSStyleDeclaration.removeProperty"))?;
            } else {
                style
                    .set_property_with_priority(property, value, priority)
                    .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))?;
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
