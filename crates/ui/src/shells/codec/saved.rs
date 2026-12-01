//! What a Codec Tool saves (ADR-0032 §5–7): the open mode, and each mode's
//! source. `main`'s `useInputLocalStorage` for the mode and `readSource` and
//! `writeSource` for the sources, each a bare JSON string under its own key.
//!
//! A Codec saves at once, with no pause for more keystrokes, and reads a
//! mode's source again whenever that mode opens.

use std::cell::RefCell;
use std::rc::Rc;

use persist::{Saved, Store};
use registry::StorageKey;

use super::mode::Mode;
use crate::shells::local_store::LocalStore;

/// Opens the store a Tool saves in.
pub(super) type Open = fn() -> Rc<dyn Store>;

/// `localStorage`.
pub(super) fn open_local() -> Rc<dyn Store> {
    Rc::new(LocalStore)
}

/// Where a Tool saves, and what it last read or wrote under each key.
pub(super) struct Saving {
    store: Rc<dyn Store>,
    /// Each mode's key and where its source is saved.
    modes: Vec<(&'static str, Option<StorageKey>)>,
    mode: RefCell<Saved<String>>,
    /// Each mode's saved source, in the order of `modes`.
    sources: RefCell<Vec<Option<Saved<String>>>>,
    /// Each mode's latest source that the store refused, in the order of
    /// `modes`. The store holds an older one, or none, so the mode's own
    /// source comes from here until a write goes through.
    refused: RefCell<Vec<Option<String>>>,
}

impl Saving {
    /// The saving of a Tool, the place of the mode saved in `modes` and the
    /// source saved for it. A mode that is absent, damaged or not one of the
    /// Tool's opens the first. Reading never writes.
    pub(super) fn open<F>(
        store: Rc<dyn Store>,
        mode_key: StorageKey,
        modes: &[Mode<F>],
    ) -> (Rc<Self>, usize, String) {
        let (saved, key) = Saved::<String>::read(&*store, mode_key.as_str());
        let saving = Self {
            store,
            modes: modes
                .iter()
                .map(|mode| (mode.key, mode.source_key))
                .collect(),
            mode: RefCell::new(saved),
            sources: RefCell::new(modes.iter().map(|_| None).collect()),
            refused: RefCell::new(modes.iter().map(|_| None).collect()),
        };
        let place = modes.iter().position(|mode| mode.key == key).unwrap_or(0);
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
        let Some(key) = self
            .modes
            .get(place)
            .and_then(|&(_, source_key)| source_key)
        else {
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
        let Some(&(key, _)) = self.modes.get(place) else {
            return;
        };
        let written = self.mode.borrow_mut().write(&*self.store, &key.to_owned());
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
