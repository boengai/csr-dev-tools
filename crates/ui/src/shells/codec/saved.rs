//! What a Codec Tool saves (ADR-0032 §5–7): the open mode, and each mode's
//! source. `main`'s `useInputLocalStorage` for the mode and `readSource` and
//! `writeSource` for the sources, each a bare JSON string under its own key.
//!
//! The mode a page's `?mode=` names opens over the saved mode, and is saved
//! only if the user switches to it.
//!
//! A Codec saves at once, with no pause for more keystrokes, and reads a
//! mode's source again whenever that mode opens.

use std::cell::RefCell;
use std::rc::Rc;

use persist::{Saved, Store};
use registry::StorageKey;

use super::mode::Mode;
use crate::shells::local_store::LocalStore;

/// What a Tool opens with: the store it saves in, and the mode its link names.
pub(super) struct Opening {
    pub(super) store: Rc<dyn Store>,
    /// The `mode` parameter of the page's URL, if it has one.
    pub(super) linked: Option<String>,
}

/// Opens the Tool: it is called once, as the Tool mounts.
pub(super) type Open = fn() -> Opening;

/// `localStorage`, and the query of the page's URL. A page with no URL to read
/// names no mode.
pub(super) fn open_local() -> Opening {
    Opening {
        store: Rc::new(LocalStore),
        linked: platform::location::query_param("mode").ok().flatten(),
    }
}

/// Where a Tool saves, and what it last read or wrote under each key.
pub(super) struct Saving<F: 'static> {
    store: Rc<dyn Store>,
    modes: &'static [Mode<F>],
    mode: RefCell<Saved<String>>,
    /// Each mode's saved source, in the order of `modes`.
    sources: RefCell<Vec<Option<Saved<String>>>>,
    /// Each mode's latest source that the store refused, in the order of
    /// `modes`. The store holds an older one, or none, so the mode's own
    /// source comes from here until a write goes through.
    refused: RefCell<Vec<Option<String>>>,
}

impl<F> Saving<F> {
    /// The saving of a Tool, the place of the mode it opens in and the source
    /// saved for it. A mode the link names (`main`'s `?mode=`) wins over the
    /// saved one, for this opening alone: it is not saved unless the user
    /// switches to it. A link or a saved mode that is absent, damaged or not
    /// one of the Tool's gives way to the next, and the first mode is last.
    /// Reading never writes.
    pub(super) fn open(
        Opening { store, linked }: Opening,
        mode_key: StorageKey,
        modes: &'static [Mode<F>],
    ) -> (Rc<Self>, usize, String) {
        let (saved, key) = Saved::<String>::read(&*store, mode_key.as_str());
        let saving = Self {
            store,
            modes,
            mode: RefCell::new(saved),
            sources: RefCell::new(modes.iter().map(|_| None).collect()),
            refused: RefCell::new(modes.iter().map(|_| None).collect()),
        };
        let named = |name: &str| modes.iter().position(|mode| mode.key == name);
        let place = linked
            .as_deref()
            .and_then(named)
            .or_else(|| named(&key))
            .unwrap_or(0);
        let source = saving.read_source(place);
        (Rc::new(saving), place, source)
    }

    /// The source saved for the mode at `place`: nothing for a mode whose
    /// source is not saved. A source the store refused is the one the user
    /// typed, so it is the one that comes back.
    pub(super) fn read_source(&self, place: usize) -> String {
        if let Some(Some(refused)) = self.refused.borrow().get(place) {
            return refused.clone();
        }
        let Some(key) = self.modes.get(place).and_then(|mode| mode.source_key) else {
            return String::new();
        };
        let (saved, source) = Saved::<String>::read(&*self.store, key.as_str());
        if let Some(slot) = self.sources.borrow_mut().get_mut(place) {
            *slot = Some(saved);
        }
        source
    }

    /// Saves the mode at `place` as the open one. A write that fails changes
    /// nothing: the Tool keeps working (ADR-0032 §7).
    pub(super) fn write_mode(&self, place: usize) {
        let Some(mode) = self.modes.get(place) else {
            return;
        };
        let written = self
            .mode
            .borrow_mut()
            .write(&*self.store, &mode.key.to_owned());
        written.unwrap_or(());
    }

    /// Saves `source` as the one of the mode at `place`, unless the mode's
    /// source is not saved. A write that fails changes nothing: the Tool keeps
    /// working, and keeps the source for as long as it is open (ADR-0032 §7).
    pub(super) fn write_source(&self, place: usize, source: &str) {
        let mut sources = self.sources.borrow_mut();
        let Some(Some(saved)) = sources.get_mut(place) else {
            return;
        };
        let written = saved.write(&*self.store, &source.to_owned());
        if let Some(refused) = self.refused.borrow_mut().get_mut(place) {
            *refused = written.is_err().then(|| source.to_owned());
        }
    }
}
