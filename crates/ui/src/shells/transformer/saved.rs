//! What a Tool saves (ADR-0032 §5–7): read on mount, written 300 ms after
//! typing stops, and flushed when the Tool closes or the page is left. `main`'s
//! `useToolFields` with a `storageKey`: a Tool's one saved field is its
//! `source`, or its fields are a type of its own ([`Stored`]) that also holds
//! what its controls chose.

use std::cell::RefCell;
use std::rc::Rc;

use persist::{Saved, Store};
use registry::StorageKey;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::run::{Open, Opened, SavedSource};
use crate::shells::local_store::LocalStore;

/// What a Tool saves under its key. A field the stored value has besides the
/// type's is kept (`Saved`), and one the type does not hold takes its default
/// (ADR-0032 §4).
pub trait Stored: Default + Serialize + DeserializeOwned + 'static {
    /// The source and the choice these fields hold. `None` for a Tool whose
    /// choice is not saved: it starts on its initial one.
    fn restored(self) -> (String, Option<String>);

    /// The fields that hold `source` and `choice`, in the form
    /// [`Picked::encode`](super::Picked::encode) gives it.
    fn of(source: &str, choice: &str) -> Self;
}

/// What the shell saves under a Tool's key unless the Tool names its own
/// fields: `{"source": "…"}`.
#[derive(Default, Deserialize, Serialize)]
pub(super) struct Fields {
    source: String,
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        (self.source, None)
    }

    fn of(source: &str, _: &str) -> Self {
        Self {
            source: source.to_owned(),
        }
    }
}

/// The saved value under one key, and the source and choice typed since it was
/// written.
pub(super) struct Saving<F: Stored> {
    store: Rc<dyn Store>,
    saved: RefCell<Saved<F>>,
    /// The latest source and choice not yet written, if there are some.
    unwritten: RefCell<Option<(String, String)>>,
}

impl<F: Stored> Saving<F> {
    /// The saving under `key`, and the source and choice it holds. A value that
    /// is absent or damaged reads as an empty source. Reading never writes.
    pub(super) fn open(store: Rc<dyn Store>, key: &str) -> (Rc<Self>, String, Option<String>) {
        let (saved, fields) = Saved::<F>::read(&*store, key);
        let saving = Self {
            store,
            saved: RefCell::new(saved),
            unwritten: RefCell::new(None),
        };
        let (source, choice) = fields.restored();
        (Rc::new(saving), source, choice)
    }
}

impl<F: Stored> SavedSource for Saving<F> {
    fn hold(&self, source: String, choice: String) {
        *self.unwritten.borrow_mut() = Some((source, choice));
    }

    /// A write that fails changes nothing: the source in use stays the one in
    /// memory, and the Tool keeps working (ADR-0032 §7). The source stays held
    /// too, so the next flush, on unmount or `pagehide`, tries it again: a
    /// full or briefly unavailable store may have recovered by then.
    fn flush(&self) {
        let Some((source, choice)) = self.unwritten.take() else {
            return;
        };
        let fields = F::of(&source, &choice);
        if self
            .saved
            .borrow_mut()
            .write(&*self.store, &fields)
            .is_err()
        {
            *self.unwritten.borrow_mut() = Some((source, choice));
        }
    }
}

/// A Tool's key, and the opener of what is saved under it. The opener is a
/// function pointer so that `persist` stays out of the module of a Tool that
/// does not name it.
#[derive(Clone, Copy)]
pub(super) struct Storage {
    pub(super) key: StorageKey,
    pub(super) open: Open,
}

impl PartialEq for Storage {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && std::ptr::fn_addr_eq(self.open, other.open)
    }
}

/// Where a Tool saves its source: `storage_key`, in `localStorage`. `F` is
/// what it saves there.
pub(super) fn saved<F: Stored>(storage_key: StorageKey) -> Storage {
    Storage {
        key: storage_key,
        open: open_local::<F>,
    }
}

/// An older shape of what a Tool saves, moved to the current one when the Tool
/// opens, before it reads what it saved (ADR-0032 decision 3).
pub(super) trait Migration {
    fn run(store: &dyn Store, key: &str);
}

/// [`saved`] for a Tool whose older shape `M` is moved first.
pub(super) fn saved_migrating<F: Stored, M: Migration>(storage_key: StorageKey) -> Storage {
    Storage {
        key: storage_key,
        open: open_migrated::<F, M>,
    }
}

/// Opens the fields saved in `localStorage` under `key`.
fn open_local<F: Stored>(key: &'static str) -> Opened {
    open_in::<F>(Rc::new(LocalStore), key)
}

/// Moves what an older version saved under `key`, then opens it.
fn open_migrated<F: Stored, M: Migration>(key: &'static str) -> Opened {
    let store = Rc::new(LocalStore);
    M::run(&*store, key);
    open_in::<F>(store, key)
}

fn open_in<F: Stored>(store: Rc<dyn Store>, key: &str) -> Opened {
    let (saving, source, choice) = Saving::<F>::open(store, key);
    (saving, source, choice)
}

#[cfg(test)]
mod tests {
    use persist::{MemoryStore, ReadFailed, WriteFailed};

    use super::*;

    const KEY: &str = "csr-dev-tools-test";

    fn open(store: &Rc<MemoryStore>) -> (Rc<Saving<Fields>>, String, Option<String>) {
        Saving::open(store.clone(), KEY)
    }

    /// The timer, the unmount and `pagehide` all call `flush`: a source held
    /// since the last write is written by the first, and the others find
    /// nothing.
    #[test]
    fn flush_writes_the_held_source_once() {
        let store = Rc::new(MemoryStore::default());
        let (saving, restored, chosen) = open(&store);
        assert_eq!((restored.as_str(), chosen), ("", None));
        saving.hold("first".to_owned(), String::new());
        saving.hold("second".to_owned(), String::new());
        assert!(store.snapshot().is_empty(), "held, not written");
        saving.flush();
        assert_eq!(store.snapshot()[KEY], r#"{"source":"second"}"#);
        store.remove(KEY).unwrap();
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
            fn remove(&self, _: &str) -> Result<(), WriteFailed> {
                Err(WriteFailed)
            }
        }
        let (saving, restored, _) = Saving::<Fields>::open(Rc::new(Full), KEY);
        assert_eq!(restored, "", "unreadable storage reads as the default");
        saving.hold("kept in memory".to_owned(), String::new());
        saving.flush();
    }

    /// A write that fails leaves the source held, so the flush on unmount or
    /// `pagehide` writes it once the store works again.
    #[test]
    fn a_failed_write_is_tried_again_by_the_next_flush() {
        use std::cell::Cell;

        struct Flaky {
            inner: MemoryStore,
            failing: Cell<bool>,
        }
        impl Store for Flaky {
            fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
                self.inner.get(key)
            }
            fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
                if self.failing.get() {
                    Err(WriteFailed)
                } else {
                    self.inner.set(key, text)
                }
            }
            fn remove(&self, key: &str) -> Result<(), WriteFailed> {
                self.inner.remove(key)
            }
        }
        let store = Rc::new(Flaky {
            inner: MemoryStore::default(),
            failing: Cell::new(true),
        });
        let (saving, _, _) = Saving::<Fields>::open(store.clone(), KEY);
        saving.hold("typed".to_owned(), String::new());
        saving.flush();
        assert!(store.inner.snapshot().is_empty(), "the write failed");
        store.failing.set(false);
        saving.flush();
        assert_eq!(store.inner.snapshot()[KEY], r#"{"source":"typed"}"#);
    }
}
