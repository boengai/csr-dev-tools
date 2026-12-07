//! The keyboard as the document hears it: presses and releases wherever focus
//! is, `<body>` included, which a Dioxus `onkeydown` does not hear.

use super::Listener;
use crate::Error;

/// What the element a key was pressed in does with keys by itself, for a
/// shortcut that must not take a key from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyTarget {
    /// A place that takes typing: an `<input>`, a `<select>`, a `<textarea>`,
    /// or an element with a `contenteditable` attribute.
    TextEntry,
    /// A `<button>` or an `<a>`, which a key can activate.
    Control,
    /// Anywhere else.
    #[default]
    Other,
}

/// A key pressed anywhere on the page, as the document's `keydown` sees it.
#[derive(Clone, Debug)]
pub struct KeyDown {
    code: String,
    key: String,
    ctrl: bool,
    meta: bool,
    shift_or_alt: bool,
    target: KeyTarget,
    #[cfg(target_arch = "wasm32")]
    /// `None` for a press built for a test.
    event: Option<web_sys::KeyboardEvent>,
}

/// Two presses are the same when they name the same key with the same
/// modifiers, in the same kind of place. The event behind one is not part of
/// that.
impl PartialEq for KeyDown {
    fn eq(&self, other: &Self) -> bool {
        let held = |press: &Self| [press.ctrl, press.meta, press.shift_or_alt];
        (&self.code, &self.key, held(self), self.target)
            == (&other.code, &other.key, held(other), other.target)
    }
}

impl Eq for KeyDown {}

impl KeyDown {
    /// A key with this code and no modifier, for tests of what a handler
    /// does with it. Its `key` is the code.
    pub fn new(code: impl Into<String>) -> Self {
        Self::chord(code, false, false)
    }

    /// A key with this code, with Ctrl and Meta held or not, for tests. Its
    /// `key` is the code.
    pub fn chord(code: impl Into<String>, ctrl: bool, meta: bool) -> Self {
        let code = code.into();
        Self {
            key: code.clone(),
            code,
            ctrl,
            meta,
            shift_or_alt: false,
            target: KeyTarget::Other,
            #[cfg(target_arch = "wasm32")]
            event: None,
        }
    }

    /// The same press with Shift or Alt held, for tests.
    #[must_use]
    pub fn with_shift_or_alt(self) -> Self {
        Self {
            shift_or_alt: true,
            ..self
        }
    }

    /// The same press made in `target`, for tests.
    #[must_use]
    pub fn pressed_in(self, target: KeyTarget) -> Self {
        Self { target, ..self }
    }

    /// The physical key, as `KeyboardEvent.code` names it (`"F8"`,
    /// `"KeyA"`), whatever the layout and the modifiers held.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// What the key means in the layout in use, as `KeyboardEvent.key` has it
    /// (`"Enter"`, `"a"`).
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Whether Ctrl was held.
    pub fn ctrl(&self) -> bool {
        self.ctrl
    }

    /// Whether Meta (⌘ on an Apple keyboard) was held.
    pub fn meta(&self) -> bool {
        self.meta
    }

    /// Whether any of Ctrl, Meta, Shift and Alt was held, for a shortcut that
    /// is a bare key.
    pub fn modified(&self) -> bool {
        self.ctrl || self.meta || self.shift_or_alt
    }

    /// Where the key was pressed.
    pub fn target(&self) -> KeyTarget {
        self.target
    }

    /// Stops what the key does by default, as `preventDefault` does, for a
    /// shortcut that handles the key itself. A press built for a test has
    /// nothing to stop.
    pub fn prevent_default(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(event) = &self.event {
            event.prevent_default();
        }
    }
}

/// A key let go, as the document's `keyup` sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyUp {
    code: String,
    key: String,
}

impl KeyUp {
    /// A release of the key with this code, for tests. Its `key` is the code.
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            key: code.clone(),
            code,
        }
    }

    /// The physical key, as [`KeyDown::code`] names it.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// What the key means, as [`KeyDown::key`] has it.
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Calls `handler` for every key pressed while the page has focus, wherever
/// focus is, `<body>` included, after the element with focus has had the
/// event. A Dioxus `onkeydown` does not hear a key pressed on `<body>`.
/// A key that a native listener below stopped with `stopPropagation` never
/// gets here. A Dioxus `stop_propagation` does not stop it: Dioxus stops
/// only its own dispatch.
/// Nothing is prevented unless the handler calls
/// [`KeyDown::prevent_default`]: what the key does by default still happens.
pub fn on_document_key_down(
    mut handler: impl FnMut(&KeyDown) + 'static,
) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        on_document_key("keydown", move |event| {
            handler(&KeyDown {
                code: event.code(),
                key: event.key(),
                ctrl: event.ctrl_key(),
                meta: event.meta_key(),
                shift_or_alt: event.shift_key() || event.alt_key(),
                target: target_of(&event),
                event: Some(event),
            });
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = &mut handler;
        Err(Error::Unsupported)
    }
}

/// Calls `handler` for every key let go while the page has focus. The page
/// does not hear a release made after focus has left it, so a held key needs
/// [`on_window_blur`](super::on_window_blur) too.
pub fn on_document_key_up(mut handler: impl FnMut(&KeyUp) + 'static) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        on_document_key("keyup", move |event| {
            handler(&KeyUp {
                code: event.code(),
                key: event.key(),
            });
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = &mut handler;
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
fn on_document_key(
    kind: &'static str,
    mut handler: impl FnMut(web_sys::KeyboardEvent) + 'static,
) -> Result<Listener, Error> {
    let document = crate::globals::document()?;
    Listener::add_to(document.into(), kind, move |event| {
        use wasm_bindgen::JsCast;
        // A browser's autofill dispatches a plain `Event` of these types.
        if let Ok(event) = event.dyn_into::<web_sys::KeyboardEvent>() {
            handler(event);
        }
    })
}

/// The kind of the element the event started at. The composed path's first
/// entry is that element even inside a shadow tree.
#[cfg(target_arch = "wasm32")]
fn target_of(event: &web_sys::KeyboardEvent) -> KeyTarget {
    use wasm_bindgen::JsCast;
    let Ok(element) = event.composed_path().get(0).dyn_into::<web_sys::Element>() else {
        return KeyTarget::Other;
    };
    match element.node_name().as_str() {
        "INPUT" | "SELECT" | "TEXTAREA" => KeyTarget::TextEntry,
        _ if element.has_attribute("contenteditable") => KeyTarget::TextEntry,
        "BUTTON" | "A" => KeyTarget::Control,
        _ => KeyTarget::Other,
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
