use std::cell::RefCell;
use std::collections::BTreeMap;

/// Where saved inputs live. Only an implementation of this touches
/// `localStorage` (ADR-0032 decision 5).
pub trait Store {
    /// The stored text. `None` when the key is absent or storage cannot be read.
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed>;
    fn remove(&self, key: &str);
}

/// Nothing was written: storage refused it, being full or unavailable, or the
/// value has no JSON. The value in memory stays the one in use (ADR-0032
/// decision 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteFailed;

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
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        self.0.borrow_mut().insert(key.to_owned(), text.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) {
        self.0.borrow_mut().remove(key);
    }
}
