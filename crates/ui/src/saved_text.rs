//! What a `custom` Tool saves (ADR-0032 §5–7), which has no shell to save it
//! as the shells do: read when the Tool mounts, written 300 ms after typing stops,
//! written at once when the Tool sets it, and written when the Tool closes or the
//! page is left. [`use_saved_text`] is `main`'s `useToolInput` with a `storageKey`,
//! whose value is the text as a bare JSON string. [`use_saved_value`] is the same
//! for a value of fields, `main`'s `useInputLocalStorage`, whose value is a JSON
//! object.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use persist::{Saved, Store};
use platform::events::on_page_hide;
use platform::timers::Timeout;
use registry::StorageKey;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::shells::local_store::LocalStore;

const DEBOUNCE: Duration = Duration::from_millis(300);

/// The value saved under one key, and the value set since it was written.
struct Saving<T> {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<T>>,
    /// The latest value not yet written, if there is one.
    unwritten: RefCell<Option<T>>,
}

impl<T: Serialize + DeserializeOwned + Default> Saving<T> {
    /// The saving under `key`, and the value it holds. A value that is absent
    /// or damaged reads as the default, and so does a field of it that is
    /// absent or of the wrong type. Reading never writes.
    fn open(store: Rc<dyn Store>, key: &str) -> (Rc<Self>, T) {
        let (saved, text) = Saved::<T>::read(&*store, key);
        let saving = Self {
            store,
            saved: RefCell::new(saved),
            unwritten: RefCell::new(None),
        };
        (Rc::new(saving), text)
    }

    fn hold(&self, text: T) {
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

/// A Tool's saved value, from [`use_saved_value`], or its text, from
/// [`use_saved_text`].
pub struct SavedValue<T: 'static> {
    value: Signal<T>,
    /// The pending write. Replacing or clearing it cancels it.
    writing: Signal<Option<Timeout>>,
    saving: Signal<Rc<Saving<T>>>,
}

impl<T> Clone for SavedValue<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SavedValue<T> {}

impl<T> PartialEq for SavedValue<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.writing == other.writing && self.saving == other.saving
    }
}

/// A Tool's saved text.
pub type SavedText = SavedValue<String>;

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
    use_saved_value(key)
}

/// The value saved under `key`, in `localStorage`, as `T` serializes: the
/// fields of a struct are a JSON object, in the order the struct declares them
/// (`main`'s `useInputLocalStorage`). It starts as the value saved, laid over
/// `T::default()`, and the Tool's page being left or closed writes what a timer
/// has not. A field of the stored object that `T` does not name is kept when
/// the value is written.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use registry::StorageKey;
/// # use serde::{Deserialize, Serialize};
/// # use ui::saved_text::use_saved_value;
/// #[derive(Clone, Default, Deserialize, Serialize)]
/// struct Fields {
///     source: String,
///     format: String,
/// }
///
/// fn editor(key: StorageKey) -> Element {
///     let mut saved = use_saved_value::<Fields>(key);
///     rsx! {
///         textarea {
///             value: saved.get().source,
///             oninput: move |event| {
///                 let fields = Fields { source: event.value(), ..saved.get() };
///                 saved.set(fields);
///             },
///         }
///     }
/// }
/// ```
pub fn use_saved_value<T>(key: StorageKey) -> SavedValue<T>
where
    T: Clone + Default + Serialize + DeserializeOwned + 'static,
{
    use_saved_value_in(key.as_str(), || Rc::new(LocalStore))
}

/// [`use_saved_value`] in the store `store` makes.
fn use_saved_value_in<T>(key: &'static str, store: fn() -> Rc<dyn Store>) -> SavedValue<T>
where
    T: Clone + Default + Serialize + DeserializeOwned + 'static,
{
    // The value read is taken once, to start the signal, so the Tool does not
    // keep a second copy of it for as long as it is open.
    let opened = use_hook(|| {
        let (saving, value) = Saving::<T>::open(store(), key);
        Rc::new((saving, RefCell::new(Some(value))))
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
    SavedValue {
        value: use_signal(|| opened.1.take().unwrap_or_default()),
        writing: use_signal(|| None),
        saving: use_signal(move || saving),
    }
}

impl<T> SavedValue<T>
where
    T: Clone + Default + Serialize + DeserializeOwned + 'static,
{
    /// The value. Reading it subscribes the component.
    pub fn get(&self) -> T {
        self.value.cloned()
    }

    /// A value the user typed: kept, and written 300 ms after the last keystroke.
    pub fn typed(&mut self, value: T) {
        let saving = self.saving.peek().clone();
        self.value.set(value.clone());
        self.writing.set(None);
        saving.hold(value);
        let write = saving.clone();
        match Timeout::start(DEBOUNCE, move || write.flush()) {
            Ok(timeout) => self.writing.set(Some(timeout)),
            // The host has no timers, so it writes at once.
            Err(_) => saving.flush(),
        }
    }

    /// A value the Tool sets, as `main`'s `setInputImmediate` sets it: kept and
    /// written at once, with no pause for more keystrokes.
    pub fn set(&mut self, value: T) {
        let saving = self.saving.peek().clone();
        self.value.set(value.clone());
        self.writing.set(None);
        saving.hold(value);
        saving.flush();
    }
}

#[cfg(test)]
mod tests;
