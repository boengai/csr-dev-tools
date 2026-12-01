//! `localStorage` as the shells' [`Store`], for the source and the mode a
//! Tool saves.

use persist::{ReadFailed, Store, WriteFailed};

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

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "csr-dev-tools-test";

    /// Storage is the host's `Unsupported` here, so a Tool opened off the
    /// browser reads and writes nothing.
    #[test]
    fn the_local_store_is_unsupported_on_the_host() {
        assert_eq!(LocalStore.get(KEY), Err(ReadFailed));
        assert_eq!(LocalStore.set(KEY, "{}"), Err(WriteFailed));
        LocalStore.remove(KEY);
    }
}
