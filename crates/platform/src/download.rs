//! Saving bytes as a file the browser downloads, as `main`'s `downloadBlob`
//! does: a `Blob`, a `blob:` URL, and a hidden `<a download>` that is clicked.

use crate::Error;

/// Hands `bytes` to the browser as a download named `filename`, typed
/// `mime_type`. The browser may ask where to save it, or refuse a download the
/// page did not ask for, so call this from the handler of a click or key press.
/// The browser throwing is [`Error::Browser`]; the host is [`Error::Unsupported`].
pub fn save_bytes(bytes: &[u8], mime_type: &str, filename: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let document = crate::globals::document()?;
        let body = document.body().ok_or(Error::Unsupported)?;
        // Revoked when it drops, after the click, as `main` revokes it in a
        // microtask.
        let url = crate::object_url::ObjectUrl::new(bytes, mime_type)?;
        let anchor: web_sys::HtmlAnchorElement = document
            .create_element("a")
            .map_err(Error::thrown("Document.createElement"))?
            .dyn_into()
            .map_err(|_| Error::WrongElement { expected: "an <a>" })?;
        anchor.set_href(url.as_str());
        anchor.set_download(filename);
        anchor.set_hidden(true);
        body.append_child(&anchor)
            .map_err(Error::thrown("Node.appendChild"))?;
        anchor.click();
        anchor.remove();
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (bytes, mime_type, filename);
        Err(Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn saving_is_unsupported_on_the_host() {
        assert_eq!(
            save_bytes(b"Hello", "text/plain", "decoded.txt"),
            Err(Error::Unsupported)
        );
    }
}
