//! Stores that fail as `localStorage` can: one that is full for a while, one that
//! refuses a delete, and one that cannot be read.
//!
//! Under `tests/`, which the copied-code gate leaves out: a trait impl that has
//! to name every method looks like a copy of any other.

use std::cell::Cell;

use persist::{MemoryStore, ReadFailed, Store, WriteFailed};

/// A store that refuses writes while `failing`, and keeps what it is given the
/// rest of the time.
pub(crate) struct Flaky {
    pub(crate) inner: MemoryStore,
    pub(crate) failing: Cell<bool>,
}

impl Flaky {
    pub(crate) fn failing() -> Self {
        Self {
            inner: MemoryStore::default(),
            failing: Cell::new(true),
        }
    }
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

/// A store that reads and writes as `inner` does, and refuses every delete.
pub(crate) struct Undeletable {
    pub(crate) inner: MemoryStore,
}

impl Store for Undeletable {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        self.inner.get(key)
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        self.inner.set(key, text)
    }

    fn remove(&self, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
}

/// A store that can be neither read nor written.
pub(crate) struct Closed;

impl Store for Closed {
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
