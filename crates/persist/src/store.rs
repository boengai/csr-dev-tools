use std::cell::RefCell;
use std::collections::BTreeMap;

/// Where saved inputs live. Only an implementation of this touches
/// `localStorage` (ADR-0032 decision 5).
pub trait Store {
    /// The stored text. `Ok(None)` only when the key is absent.
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed>;
    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed>;
    fn remove(&self, key: &str);

    /// Delete `key` and say whether storage did it. `Err` is storage
    /// refusing the delete, so the key may still hold its text. An absent key
    /// is not an error.
    ///
    /// The default calls [`Store::remove`] and reports success, which is right
    /// only for a store whose delete cannot fail. A store that can fail must
    /// override it, or a refused delete is reported as done.
    fn try_remove(&self, key: &str) -> Result<(), WriteFailed> {
        self.remove(key);
        Ok(())
    }
}

/// Nothing was written or deleted: storage refused it, being full or
/// unavailable, or the value has no JSON. The value in memory stays the one in use (ADR-0032
/// decision 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteFailed;

/// Storage could not be read, so the key may hold a value: a migration then
/// leaves everything as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadFailed;

/// A [`Store`] held in memory, for native tests.
#[derive(Debug, Default)]
pub struct MemoryStore(RefCell<BTreeMap<String, String>>);

impl MemoryStore {
    /// Every key and its text.
    pub fn snapshot(&self) -> BTreeMap<String, String> {
        self.0.borrow().clone()
    }
}

impl<K: Into<String>, V: Into<String>> FromIterator<(K, V)> for MemoryStore {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(entries: I) -> Self {
        let entries = entries.into_iter();
        Self(RefCell::new(
            entries.map(|(k, v)| (k.into(), v.into())).collect(),
        ))
    }
}

impl Store for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        Ok(self.0.borrow().get(key).cloned())
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        self.0.borrow_mut().insert(key.to_owned(), text.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) {
        self.0.borrow_mut().remove(key);
    }

    fn try_remove(&self, key: &str) -> Result<(), WriteFailed> {
        self.0.borrow_mut().remove(key);
        Ok(())
    }
}
