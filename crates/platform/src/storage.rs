//! `localStorage`, the browser's key-value store for a Tool's saved input
//! (ADR-0032 §5, ADR-0035 §8). `persist` reads and writes through its `Store`
//! trait, which `ui` implements over these three calls, so no restore logic is
//! here: a key and its text go in and come out as they are.

use crate::Error;

/// The text saved under `key`, or `None` when the key is absent. A browser
/// that blocks storage (a privacy mode, site data turned off) throws on access:
/// that is [`Error::Browser`], and a page with no `localStorage` is
/// [`Error::Unsupported`].
pub fn get(key: &str) -> Result<Option<String>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        local_storage()?
            .get_item(key)
            .map_err(Error::thrown("Storage.getItem"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        Err(Error::Unsupported)
    }
}

/// Saves `text` under `key`. A full or blocked store throws, which is
/// [`Error::Browser`]; the caller keeps the value it has in memory.
pub fn set(key: &str, text: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        local_storage()?
            .set_item(key, text)
            .map_err(Error::thrown("Storage.setItem"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (key, text);
        Err(Error::Unsupported)
    }
}

/// Removes `key`. A key that is absent is not an error.
pub fn remove(key: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        local_storage()?
            .remove_item(key)
            .map_err(Error::thrown("Storage.removeItem"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        Err(Error::Unsupported)
    }
}

/// `window.localStorage`. Reading the property itself throws where storage is
/// blocked, and is `null` where there is none.
#[cfg(target_arch = "wasm32")]
fn local_storage() -> Result<web_sys::Storage, Error> {
    crate::globals::window()?
        .local_storage()
        .map_err(Error::thrown("Window.localStorage"))?
        .ok_or(Error::Unsupported)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn storage_is_unsupported_on_the_host() {
        assert_eq!(get("key"), Err(Error::Unsupported));
        assert_eq!(set("key", "text"), Err(Error::Unsupported));
        assert_eq!(remove("key"), Err(Error::Unsupported));
    }
}
