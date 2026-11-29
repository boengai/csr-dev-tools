//! Event listeners the Dioxus event system does not give: ones that run
//! inside the browser's dispatch (so `cancel` can be prevented) and that
//! ignore events bubbling up from children.

use crate::{ElementRef, Error};

/// A listener on an element. Dropping it removes the listener.
#[must_use = "dropping a Listener removes it at once"]
pub struct Listener {
    #[cfg(target_arch = "wasm32")]
    target: web_sys::EventTarget,
    #[cfg(target_arch = "wasm32")]
    kind: &'static str,
    #[cfg(target_arch = "wasm32")]
    callback: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
    #[cfg(not(target_arch = "wasm32"))]
    _host: (),
}

#[cfg(target_arch = "wasm32")]
impl Listener {
    pub(crate) fn add(
        element: &ElementRef,
        kind: &'static str,
        handler: impl FnMut(web_sys::Event) + 'static,
    ) -> Result<Self, Error> {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;
        let callback = Closure::<dyn FnMut(web_sys::Event)>::new(handler);
        let target: web_sys::EventTarget = element.element().clone().into();
        target
            .add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())
            .map_err(Error::thrown("EventTarget.addEventListener"))?;
        Ok(Self {
            target,
            kind,
            callback,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Listener {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        // Removing a listener that is attached cannot throw.
        drop(self.target.remove_event_listener_with_callback(
            self.kind,
            self.callback.as_ref().unchecked_ref(),
        ));
    }
}

/// Calls `handler` when a CSS transition on the element itself ends. Ends
/// of transitions on its children, which bubble up, and on its
/// pseudo-elements such as a dialog's `::backdrop`, which fire on the
/// element too, are ignored. A
/// transition that never runs (reduced motion, no change) fires nothing,
/// so pair this with a [`Timeout`](crate::timers::Timeout) (ADR-0034 §8).
pub fn on_transition_end(
    element: &ElementRef,
    mut handler: impl FnMut() + 'static,
) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let own: web_sys::EventTarget = element.element().clone().into();
        Listener::add(element, "transitionend", move |event| {
            use wasm_bindgen::JsCast;
            let on_own_box = event
                .dyn_ref::<web_sys::TransitionEvent>()
                .is_some_and(|transition| transition.pseudo_element().is_empty());
            if on_own_box && event.target().is_some_and(|target| target == own) {
                handler();
            }
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (element, &mut handler);
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn transition_end_is_unsupported_on_the_host() {
        let element = ElementRef::host();
        assert!(on_transition_end(&element, || {}).is_err_and(|e| e == Error::Unsupported));
    }
}
