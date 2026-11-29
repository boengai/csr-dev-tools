//! Locking page scroll while a modal is open (ADR-0034 §3).
//!
//! The lock sets `overflow: hidden` on `<body>` through the CSSOM, which the
//! CSP allows (ADR-0034 §11). No scrollbar gap is made up for: `#root` fills
//! the viewport with `overflow: hidden`, so the page has no scrollbar.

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
            let held = body_overflow::LOCKS_HELD.get();
            if held == 0 {
                body_overflow::lock()?;
            }
            body_overflow::LOCKS_HELD.set(held + 1);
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
        let held = body_overflow::LOCKS_HELD.get().saturating_sub(1);
        body_overflow::LOCKS_HELD.set(held);
        if held == 0 {
            // Nothing to report to: the modal is already gone.
            drop(body_overflow::unlock());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod body_overflow {
    use std::cell::{Cell, RefCell};

    use crate::Error;

    thread_local! {
        pub(super) static LOCKS_HELD: Cell<u32> = const { Cell::new(0) };
        /// `<body>`'s own inline `overflow` before the first lock.
        static OVERFLOW_BEFORE: RefCell<String> = const { RefCell::new(String::new()) };
    }

    const OVERFLOW: &str = "overflow";

    fn body_style() -> Result<web_sys::CssStyleDeclaration, Error> {
        use web_sys::HtmlElement;
        crate::globals::document()?
            .body()
            .as_ref()
            .map(HtmlElement::style)
            .ok_or(Error::Unsupported)
    }

    pub(super) fn lock() -> Result<(), Error> {
        let style = body_style()?;
        let before = style
            .get_property_value(OVERFLOW)
            .map_err(Error::thrown("CSSStyleDeclaration.getPropertyValue"))?;
        style
            .set_property(OVERFLOW, "hidden")
            .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))?;
        OVERFLOW_BEFORE.replace(before);
        Ok(())
    }

    pub(super) fn unlock() -> Result<(), Error> {
        let style = body_style()?;
        let before = OVERFLOW_BEFORE.take();
        if before.is_empty() {
            style
                .remove_property(OVERFLOW)
                .map_err(Error::thrown("CSSStyleDeclaration.removeProperty"))?;
        } else {
            style
                .set_property(OVERFLOW, &before)
                .map_err(Error::thrown("CSSStyleDeclaration.setProperty"))?;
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
