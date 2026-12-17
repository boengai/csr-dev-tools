use dioxus::events::MountedEvent;

use crate::Error;

/// An element of the page, taken from `onmounted`. Opaque: `ui` and Tools
/// hand it back to `platform` calls and never see the browser type.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementRef {
    #[cfg(target_arch = "wasm32")]
    element: web_sys::Element,
    #[cfg(not(target_arch = "wasm32"))]
    _host: (),
}

impl ElementRef {
    /// The element an `onmounted` event was fired for.
    ///
    /// ```ignore
    /// dialog { onmounted: move |event| frame.set(ElementRef::from_mounted(&event).ok()) }
    /// ```
    pub fn from_mounted(event: &MountedEvent) -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            mounted_element(event)
                .map(|element| Self { element })
                .ok_or(Error::Unsupported)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
            Err(Error::Unsupported)
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn element(&self) -> &web_sys::Element {
        &self.element
    }

    /// An element the browser test made.
    #[cfg(all(test, target_arch = "wasm32"))]
    pub(crate) fn of(element: web_sys::Element) -> Self {
        Self { element }
    }

    /// Only the host tests can make one, to prove each call taking an
    /// element returns `Unsupported`.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn host() -> Self {
        Self { _host: () }
    }
}

#[cfg(target_arch = "wasm32")]
#[expect(
    clippy::disallowed_methods,
    reason = "platform is the one crate that turns a mounted event into an element (ADR-0035 §8)"
)]
fn mounted_element(event: &MountedEvent) -> Option<web_sys::Element> {
    event.data().downcast::<web_sys::Element>().cloned()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::rc::Rc;

    use dioxus::events::MountedData;
    use dioxus::prelude::Event;

    use super::*;

    #[test]
    fn a_mounted_event_without_a_browser_is_unsupported() {
        let event = Event::new(Rc::new(MountedData::from(())), false);
        assert_eq!(ElementRef::from_mounted(&event), Err(Error::Unsupported));
    }
}
