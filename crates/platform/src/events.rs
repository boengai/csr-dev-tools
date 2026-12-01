//! Event listeners the Dioxus event system does not give: ones that run
//! inside the browser's dispatch (so `cancel` can be prevented), that
//! ignore events bubbling up from children, and ones on the document and
//! the window, which Dioxus does not reach: it listens on its mount element.

use crate::{ElementRef, Error};

/// A listener on an element, the document or the window. Dropping it removes
/// the listener.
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
        Self::add_to(element.element().clone().into(), kind, handler)
    }

    fn add_to(
        target: web_sys::EventTarget,
        kind: &'static str,
        handler: impl FnMut(web_sys::Event) + 'static,
    ) -> Result<Self, Error> {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;
        let callback = Closure::<dyn FnMut(web_sys::Event)>::new(handler);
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

/// A key pressed anywhere on the page, as the document's `keydown` sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyDown {
    code: String,
}

impl KeyDown {
    /// A key with this code, for tests of what a handler does with it.
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }

    /// The physical key, as `KeyboardEvent.code` names it (`"F8"`,
    /// `"KeyA"`), whatever the layout and the modifiers held.
    pub fn code(&self) -> &str {
        &self.code
    }
}

/// Calls `handler` for every key pressed while the page has focus, wherever
/// focus is, `<body>` included, after the element with focus has had the
/// event. A Dioxus `onkeydown` does not hear a key pressed on `<body>`.
/// A key that a native listener below stopped with `stopPropagation` never
/// gets here. A Dioxus `stop_propagation` does not stop it: Dioxus stops
/// only its own dispatch.
/// Nothing is prevented: what the key does by default still happens.
pub fn on_document_key_down(
    mut handler: impl FnMut(&KeyDown) + 'static,
) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let document = crate::globals::document()?;
        Listener::add_to(document.into(), "keydown", move |event| {
            use wasm_bindgen::JsCast;
            if let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() {
                handler(&KeyDown::new(key.code()));
            }
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = &mut handler;
        Err(Error::Unsupported)
    }
}

/// Calls `handler` when the window loses focus: the user moved to another
/// window or tab, or into an `<iframe>`. Focus moving between elements of
/// the page does not call it.
pub fn on_window_blur(handler: impl FnMut() + 'static) -> Result<Listener, Error> {
    on_window("blur", handler)
}

/// Calls `handler` when the window gets focus back.
pub fn on_window_focus(handler: impl FnMut() + 'static) -> Result<Listener, Error> {
    on_window("focus", handler)
}

/// Calls `handler` when the page is being left: closed, reloaded or navigated
/// away from, or sent to the back-forward cache. It is the last moment to save
/// what a timer has not yet written, since a tab closed in that window never
/// runs the timer.
pub fn on_page_hide(handler: impl FnMut() + 'static) -> Result<Listener, Error> {
    on_window("pagehide", handler)
}

/// A listener on the window, outside the capture phase. `blur` and `focus` do
/// not bubble, so it hears only the window's own.
fn on_window(kind: &'static str, mut handler: impl FnMut() + 'static) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let window = crate::globals::window()?;
        Listener::add_to(window.into(), kind, move |_| handler())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (kind, &mut handler);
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

    #[test]
    fn document_and_window_listeners_are_unsupported_on_the_host() {
        assert!(on_document_key_down(|_| {}).is_err_and(|e| e == Error::Unsupported));
        assert!(on_window_blur(|| {}).is_err_and(|e| e == Error::Unsupported));
        assert!(on_window_focus(|| {}).is_err_and(|e| e == Error::Unsupported));
        assert!(on_page_hide(|| {}).is_err_and(|e| e == Error::Unsupported));
    }

    #[test]
    fn a_key_down_gives_its_code() {
        assert_eq!(KeyDown::new("F8").code(), "F8");
    }
}
