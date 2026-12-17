//! What the comparator Tools save (ADR-0032 §5–7): `main`'s `useToolFields`
//! with a `storageKey`, over the two texts, as `{"original": …, "modified": …}`.
//! Read on mount, written 300 ms after typing stops, and flushed when the Tool
//! closes or the page is left.

use std::cell::RefCell;
use std::rc::Rc;

use persist::{Saved, Store};
use platform::timers::Timeout;
use serde::{Deserialize, Serialize};

use super::run::DEBOUNCE;
use crate::shells::local_store::LocalStore;

/// The two texts, in `main`'s key order. A field the stored value has besides
/// these is kept, and one it lacks or holds as another type takes its default
/// (`Saved`, ADR-0032 §4).
#[derive(Default, Deserialize, Serialize)]
pub(super) struct Fields {
    pub(super) original: String,
    pub(super) modified: String,
}

/// The value saved under one key, and the texts typed since it was written.
pub(super) struct Saving {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<Fields>>,
    /// The latest texts not yet written, if there are some.
    unwritten: RefCell<Option<Fields>>,
}

/// The saving under `key` and the texts it holds. A value that is absent or
/// damaged reads as empty texts. Reading never writes.
pub(super) fn open(store: Rc<dyn Store>, key: &str) -> (Rc<Saving>, Fields) {
    let (saved, fields) = Saved::<Fields>::read(&*store, key);
    let saving = Saving {
        store,
        saved: RefCell::new(saved),
        unwritten: RefCell::new(None),
    };
    (Rc::new(saving), fields)
}

/// [`open`] over `localStorage`.
pub(super) fn open_local(key: &'static str) -> (Rc<Saving>, Fields) {
    open(Rc::new(LocalStore), key)
}

impl Saving {
    /// Takes the texts to be written by the next [`flush`](Self::flush).
    pub(super) fn hold(&self, original: String, modified: String) {
        *self.unwritten.borrow_mut() = Some(Fields { original, modified });
    }

    /// Takes the texts, and writes them once the user pauses: the timer to keep
    /// until then, and none when the host has no timers, which writes at once.
    pub(super) fn hold_for_later(
        self: &Rc<Self>,
        original: String,
        modified: String,
    ) -> Option<Timeout> {
        self.hold(original, modified);
        let write = Rc::clone(self);
        let timeout = Timeout::start(DEBOUNCE, move || write.flush());
        if timeout.is_err() {
            self.flush();
        }
        timeout.ok()
    }

    /// Writes what was held. A write that fails changes nothing: the texts in
    /// use stay the ones in memory, and the Tool keeps working (ADR-0032 §7).
    /// They stay held too, so the next flush, on unmount or `pagehide`, tries
    /// again: a full or briefly unavailable store may have recovered by then.
    pub(super) fn flush(&self) {
        let Some(fields) = self.unwritten.take() else {
            return;
        };
        if self
            .saved
            .borrow_mut()
            .write(&*self.store, &fields)
            .is_err()
        {
            *self.unwritten.borrow_mut() = Some(fields);
        }
    }
}
