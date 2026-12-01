//! The source a Tool saves (ADR-0032 §5–7): read on mount, written 300 ms
//! after typing stops, and flushed when the Tool closes or the page is left.
//! `main`'s `useToolFields` with a `storageKey`, for a Tool whose one saved
//! field is its `source`.

use std::cell::RefCell;
use std::rc::Rc;

use persist::{ReadFailed, Saved, Store, WriteFailed};

use super::run::{Opened, SavedSource};
use serde::{Deserialize, Serialize};

/// What the shell saves under a Tool's key: `{"source": "…"}`. A field the
/// stored value has besides it is kept (`Saved`).
#[derive(Default, Deserialize, Serialize)]
struct Fields {
    source: String,
}

/// `localStorage`, through `platform`.
pub(super) struct LocalStore;

impl Store for LocalStore {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        platform::storage::get(key).map_err(|_| ReadFailed)
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        platform::storage::set(key, text).map_err(|_| WriteFailed)
    }

    fn remove(&self, key: &str) {
        // A key that cannot be removed stays, as a failed write does.
        drop(platform::storage::remove(key));
    }
}

/// The saved value under one key, and the source typed since it was written.
pub(super) struct Saving {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<Fields>>,
    /// The latest source not yet written, if there is one.
    unwritten: RefCell<Option<String>>,
}

impl Saving {
    /// The saving under `key`, and the source it holds. A value that is absent
    /// or damaged reads as an empty source. Reading never writes.
    pub(super) fn open(store: Rc<dyn Store>, key: &str) -> (Rc<Self>, String) {
        let (saved, fields) = Saved::<Fields>::read(&*store, key);
        let saving = Self {
            store,
            saved: RefCell::new(saved),
            unwritten: RefCell::new(None),
        };
        (Rc::new(saving), fields.source)
    }
}

impl SavedSource for Saving {
    fn hold(&self, source: String) {
        *self.unwritten.borrow_mut() = Some(source);
    }

    /// A write that fails changes nothing: the source in use stays the one in
    /// memory, and the Tool keeps working (ADR-0032 §7).
    fn flush(&self) {
        let Some(source) = self.unwritten.take() else {
            return;
        };
        self.saved
            .borrow_mut()
            .write(&*self.store, &Fields { source })
            .ok();
    }
}

/// Opens the source saved in `localStorage` under `key`.
pub(super) fn open_local(key: &'static str) -> Opened {
    let (saving, source) = Saving::open(Rc::new(LocalStore), key);
    (saving, source)
}

#[cfg(test)]
mod tests {
    use persist::MemoryStore;

    use super::*;

    const KEY: &str = "csr-dev-tools-test";

    fn open(store: &Rc<MemoryStore>) -> (Rc<Saving>, String) {
        Saving::open(store.clone(), KEY)
    }

    /// The timer, the unmount and `pagehide` all call `flush`: a source held
    /// since the last write is written by the first, and the others find
    /// nothing.
    #[test]
    fn flush_writes_the_held_source_once() {
        let store = Rc::new(MemoryStore::default());
        let (saving, restored) = open(&store);
        assert_eq!(restored, "");
        saving.hold("first".to_owned());
        saving.hold("second".to_owned());
        assert!(store.snapshot().is_empty(), "held, not written");
        saving.flush();
        assert_eq!(store.snapshot()[KEY], r#"{"source":"second"}"#);
        store.remove(KEY);
        saving.flush();
        assert!(store.snapshot().is_empty(), "nothing held, nothing written");
    }

    /// A failed write is swallowed (ADR-0032 §7).
    #[test]
    fn a_failed_write_is_not_an_error() {
        struct Full;
        impl Store for Full {
            fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
                Err(ReadFailed)
            }
            fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
                Err(WriteFailed)
            }
            fn remove(&self, _: &str) {}
        }
        let (saving, restored) = Saving::open(Rc::new(Full), KEY);
        assert_eq!(restored, "", "unreadable storage reads as the default");
        saving.hold("kept in memory".to_owned());
        saving.flush();
    }

    /// Storage is the host's `Unsupported` here, so a Tool opened off the
    /// browser reads and writes nothing.
    #[test]
    fn the_local_store_is_unsupported_on_the_host() {
        assert_eq!(LocalStore.get(KEY), Err(ReadFailed));
        assert_eq!(LocalStore.set(KEY, "{}"), Err(WriteFailed));
        LocalStore.remove(KEY);
    }
}
