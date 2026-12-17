//! Pointer capture (ADR-0039 §3): while an element holds the capture of a
//! pointer, every pointer event of that pointer goes to the element, even
//! when the pointer has left it or the window. A drag handle, a resize
//! handle and a canvas pan each hold it from `pointerdown` to `pointerup`.
//!
//! Dioxus 0.7.10 has no capture API. Its pointer events carry the pointer's
//! id (`PointerEvent::pointer_id`), which is what both calls take.
//!
//! ```ignore
//! onpointerdown: move |event| {
//!     if let Some(element) = handle() {
//!         let _ = pointer::set_pointer_capture(&element, event.pointer_id());
//!     }
//! }
//! ```

use crate::{ElementRef, Error};

/// `element.setPointerCapture(pointer_id)`: the element gets the pointer's
/// events until it lets go, the pointer is released, or the element leaves
/// the page.
///
/// The browser throws for an id that is no active pointer, or for a pointer
/// that is up, and the call returns that as [`Error::Browser`]. Call it from
/// the `pointerdown` handler, while the pointer is down.
pub fn set_pointer_capture(element: &ElementRef, pointer_id: i32) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        element
            .element()
            .set_pointer_capture(pointer_id)
            .map_err(Error::thrown("Element.setPointerCapture"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (element, pointer_id);
        Err(Error::Unsupported)
    }
}

/// `element.releasePointerCapture(pointer_id)`: lets go of the capture.
///
/// The browser lets go by itself after `pointerup` and `pointercancel`, so
/// a release that comes late finds no pointer to release. That is the state
/// the caller wanted, so it is `Ok`, as is a release of a pointer another
/// element holds. Any other throw is an [`Error::Browser`].
pub fn release_pointer_capture(element: &ElementRef, pointer_id: i32) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        match element.element().release_pointer_capture(pointer_id) {
            Ok(()) => Ok(()),
            Err(thrown)
                if thrown
                    .dyn_ref::<web_sys::DomException>()
                    .is_some_and(|exception| exception.name() == "NotFoundError") =>
            {
                Ok(())
            }
            Err(thrown) => Err(Error::thrown("Element.releasePointerCapture")(thrown)),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (element, pointer_id);
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn capture_calls_are_unsupported_on_the_host() {
        let element = ElementRef::host();
        assert_eq!(set_pointer_capture(&element, 1), Err(Error::Unsupported));
        assert_eq!(
            release_pointer_capture(&element, 1),
            Err(Error::Unsupported)
        );
    }
}
