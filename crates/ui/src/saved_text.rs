//! The text a `custom` Tool saves (ADR-0032 §5–7), which has no shell to save it
//! as the shells do: read when the Tool mounts, written 300 ms after typing stops,
//! written at once when the Tool sets it, and written when the Tool closes or the
//! page is left. `main`'s `useToolInput` with a `storageKey`, whose value is the
//! text as a bare JSON string.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use persist::{Saved, Store};
use platform::events::on_page_hide;
use platform::timers::Timeout;
use registry::StorageKey;

use crate::shells::local_store::LocalStore;

const DEBOUNCE: Duration = Duration::from_millis(300);

/// The text saved under one key, and the text typed since it was written.
struct Saving {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<String>>,
    /// The latest text not yet written, if there is some.
    unwritten: RefCell<Option<String>>,
}

impl Saving {
    /// The saving under `key`, and the text it holds. A value that is absent,
    /// damaged or not a string reads as an empty text. Reading never writes.
    fn open(store: Rc<dyn Store>, key: &str) -> (Rc<Self>, String) {
        let (saved, text) = Saved::<String>::read(&*store, key);
        let saving = Self {
            store,
            saved: RefCell::new(saved),
            unwritten: RefCell::new(None),
        };
        (Rc::new(saving), text)
    }

    fn hold(&self, text: String) {
        *self.unwritten.borrow_mut() = Some(text);
    }

    /// Writes what was held. A write that fails changes nothing: the text in use
    /// stays the one in memory, and the Tool keeps working (ADR-0032 §7). It stays
    /// held too, so the next flush, on unmount or `pagehide`, tries it again: a
    /// full or briefly unavailable store may have recovered by then.
    fn flush(&self) {
        let Some(text) = self.unwritten.take() else {
            return;
        };
        if self.saved.borrow_mut().write(&*self.store, &text).is_err() {
            *self.unwritten.borrow_mut() = Some(text);
        }
    }
}

/// A Tool's saved text, from [`use_saved_text`].
#[derive(Clone, Copy, PartialEq)]
pub struct SavedText {
    text: Signal<String>,
    /// The pending write. Replacing or clearing it cancels it.
    writing: Signal<Option<Timeout>>,
    saving: Signal<Rc<Saving>>,
}

/// The text saved under `key`, in `localStorage`. It starts as the text saved,
/// and the Tool's page being left or closed writes what a timer has not.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use registry::StorageKey;
/// # use ui::saved_text::use_saved_text;
/// fn editor(key: StorageKey) -> Element {
///     let mut text = use_saved_text(key);
///     rsx! {
///         textarea {
///             value: text.get(),
///             oninput: move |event| text.typed(event.value()),
///         }
///     }
/// }
/// ```
pub fn use_saved_text(key: StorageKey) -> SavedText {
    use_saved_text_in(key.as_str(), || Rc::new(LocalStore))
}

/// [`use_saved_text`] in the store `store` makes.
fn use_saved_text_in(key: &'static str, store: fn() -> Rc<dyn Store>) -> SavedText {
    // The text read is taken once, to start the signal, so the Tool does not
    // keep a second copy of it for as long as it is open.
    let opened = use_hook(|| {
        let (saving, text) = Saving::open(store(), key);
        Rc::new((saving, RefCell::new(text)))
    });
    let saving = opened.0.clone();
    // The page being left runs no timer, so it flushes the write the timer would
    // have made. The listener goes with the Tool.
    use_hook({
        let saving = saving.clone();
        move || Rc::new(on_page_hide(move || saving.flush()).ok())
    });
    use_drop({
        let saving = saving.clone();
        move || saving.flush()
    });
    SavedText {
        text: use_signal(|| opened.1.take()),
        writing: use_signal(|| None),
        saving: use_signal(move || saving),
    }
}

impl SavedText {
    /// The text. Reading it subscribes the component.
    pub fn get(&self) -> String {
        self.text.cloned()
    }

    /// Text the user typed: kept, and written 300 ms after the last keystroke.
    pub fn typed(&mut self, text: String) {
        let saving = self.saving.peek().clone();
        self.text.set(text.clone());
        self.writing.set(None);
        saving.hold(text);
        let write = saving.clone();
        match Timeout::start(DEBOUNCE, move || write.flush()) {
            Ok(timeout) => self.writing.set(Some(timeout)),
            // The host has no timers, so it writes at once.
            Err(_) => saving.flush(),
        }
    }

    /// Text the Tool sets, as `main`'s `setInputImmediate` sets it: kept and
    /// written at once, with no pause for more keystrokes.
    pub fn set(&mut self, text: String) {
        let saving = self.saving.peek().clone();
        self.text.set(text.clone());
        self.writing.set(None);
        saving.hold(text);
        saving.flush();
    }
}

#[cfg(test)]
mod tests;
