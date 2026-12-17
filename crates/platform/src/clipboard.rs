//! The clipboard: `navigator.clipboard.writeText`, as `main`'s
//! `useCopyToClipboard` calls it.

use crate::Error;

/// Writes `text` to the clipboard. The browser may refuse, for example
/// without the page's focus, and then this is [`Error::Browser`]. A page
/// with no clipboard, as one served over plain HTTP has none, is
/// [`Error::Unsupported`].
pub fn write_text(text: &str) -> impl Future<Output = Result<(), Error>> + use<> {
    #[cfg(target_arch = "wasm32")]
    {
        // Settling now, not on first poll, so a refusal is handled even if
        // the future is dropped unpolled.
        let settling =
            clipboard().map(|clipboard| crate::promise::settle(&clipboard.write_text(text)));
        async move {
            settling?
                .await
                .map(drop)
                .map_err(Error::thrown("Clipboard.writeText"))
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
        std::future::ready(Err(Error::Unsupported))
    }
}

/// `navigator.clipboard`, which only a secure page has. web-sys types it as
/// always there, so calling through a missing one would throw.
#[cfg(target_arch = "wasm32")]
fn clipboard() -> Result<web_sys::Clipboard, Error> {
    use wasm_bindgen::JsCast;
    let navigator = crate::globals::window()?.navigator();
    js_sys::Reflect::get(&navigator, &"clipboard".into())
        .ok()
        .and_then(|clipboard| clipboard.dyn_into().ok())
        .ok_or(Error::Unsupported)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    #[test]
    fn writing_is_unsupported_on_the_host() {
        let mut write = pin!(write_text("copied"));
        let mut context = Context::from_waker(Waker::noop());
        assert_eq!(
            write.as_mut().poll(&mut context),
            Poll::Ready(Err(Error::Unsupported))
        );
    }
}
