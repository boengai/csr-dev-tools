//! The starred zones: a list of ids saved under a key of their own, as
//! `main`'s `readJsonStorage` and `writeJsonStorage` hold them.

use std::cell::RefCell;
use std::rc::Rc;

use persist::Saved;

use crate::shells::local_store::LocalStore;

/// The starred zones as saved, and where to save them again.
#[derive(Clone)]
pub(super) struct Favorites(Rc<RefCell<Saved<Vec<String>>>>);

impl Favorites {
    /// The list saved under `key`: what is absent, unreadable or not text is
    /// left out.
    pub(super) fn open(key: &'static str) -> (Self, Vec<String>) {
        let (saved, list) = Saved::<Vec<String>>::read(&LocalStore, key);
        (Self(Rc::new(RefCell::new(saved))), list)
    }

    /// Saves `list`. A write that fails changes nothing: the list in use stays
    /// the one in memory (ADR-0032 §7).
    pub(super) fn save(&self, list: &[String]) {
        self.0.borrow_mut().write(&LocalStore, &list.to_vec()).ok();
    }
}

/// `list` with `id` starred, or not starred if it was, in the order `main`
/// keeps: new stars go last.
pub(super) fn toggled(list: &[String], id: &str) -> Vec<String> {
    if list.iter().any(|starred| starred == id) {
        list.iter()
            .filter(|starred| *starred != id)
            .cloned()
            .collect()
    } else {
        list.iter().cloned().chain([id.to_owned()]).collect()
    }
}
