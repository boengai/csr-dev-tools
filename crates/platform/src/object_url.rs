//! Object URLs: a `blob:` URL for some bytes, or for a picked file, as `main`'s
//! `useBlobUrl` makes one for an `<img>` to show. The browser holds the bytes
//! for as long as the URL is not revoked, so [`ObjectUrl`] revokes it when
//! dropped.

use crate::Error;
use crate::file::FileRef;

/// A `blob:` URL of some bytes or of a file. Dropping it revokes the URL (`URL.revokeObjectURL`),
/// so keep it for as long as the page shows the URL.
#[derive(Debug)]
pub struct ObjectUrl {
    url: String,
}

impl ObjectUrl {
    /// A URL for `bytes`, of `mime_type` (`URL.createObjectURL` of a `Blob`).
    /// The browser throwing is [`Error::Browser`]; the host is
    /// [`Error::Unsupported`].
    pub fn new(bytes: &[u8], mime_type: &str) -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            Self::of_blob(&crate::blob::from_bytes(bytes, mime_type)?)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (bytes, mime_type);
            Err(Error::Unsupported)
        }
    }

    /// A URL for a picked file (`URL.createObjectURL(file)`), made at once:
    /// the file is not read, so none of it is copied into the page's own
    /// memory. A file that can no longer be read still gets a URL, which then
    /// loads nothing. The browser throwing is [`Error::Browser`]; the host is
    /// [`Error::Unsupported`].
    pub fn of_file(file: &FileRef) -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            let file = file.web_file().ok_or(Error::Unsupported)?;
            Self::of_blob(file)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = file;
            Err(Error::Unsupported)
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn of_blob(blob: &web_sys::Blob) -> Result<Self, Error> {
        web_sys::Url::create_object_url_with_blob(blob)
            .map(|url| Self { url })
            .map_err(Error::thrown("URL.createObjectURL"))
    }

    /// The URL, for an `<img src>`.
    pub fn as_str(&self) -> &str {
        &self.url
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for ObjectUrl {
    fn drop(&mut self) {
        // There is nothing to do about a URL that will not revoke.
        drop(web_sys::Url::revoke_object_url(&self.url));
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn making_one_is_unsupported_on_the_host() {
        assert!(matches!(
            ObjectUrl::new(b"bytes", "image/png"),
            Err(Error::Unsupported)
        ));
    }

    #[test]
    fn a_url_reads_back_as_it_was_made() {
        let url = ObjectUrl {
            url: "blob:null/1".to_owned(),
        };
        assert_eq!(url.as_str(), "blob:null/1");
    }
}
