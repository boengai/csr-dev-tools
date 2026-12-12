//! `localStorage` as the shells' [`Store`], for the source and the mode a
//! Tool saves.

use persist::{ReadFailed, Store, WriteFailed};

/// `localStorage`, through `platform`.
pub(crate) struct LocalStore;

impl Store for LocalStore {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        platform::storage::get(key).map_err(|_| ReadFailed)
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        platform::storage::set(key, text).map_err(|_| WriteFailed)
    }

    fn remove(&self, key: &str) {
        // A key that cannot be removed stays, as a failed write does.
        self.try_remove(key).ok();
    }

    fn try_remove(&self, key: &str) -> Result<(), WriteFailed> {
        platform::storage::remove(key).map_err(|_| WriteFailed)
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

    /// A delete that storage refuses is reported, so a handoff that cannot be
    /// cleared is not handed over (#724). Off the browser every delete is one.
    #[test]
    fn a_delete_the_host_cannot_make_is_reported() {
        assert_eq!(LocalStore.try_remove(KEY), Err(WriteFailed));
    }
}
