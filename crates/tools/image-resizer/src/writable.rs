//! The formats this browser writes, found once: `main`'s
//! `detectEncodableImageFormats` is asked on every render, and a browser's
//! encoders do not change while a page is open.

use std::cell::RefCell;

use platform::image::writable_formats;

thread_local! {
    static WRITABLE: RefCell<Option<Vec<&'static str>>> = const { RefCell::new(None) };
}

/// The types the browser writes, asked of it the first time.
pub(crate) async fn writable() -> Vec<&'static str> {
    if let Some(found) = WRITABLE.with_borrow(Clone::clone) {
        return found;
    }
    let found: Vec<&'static str> = writable_formats()
        .await
        .into_iter()
        .map(platform::image::Format::mime_type)
        .collect();
    WRITABLE.with_borrow_mut(|held| *held = Some(found.clone()));
    found
}

/// The types the browser writes, if they have been asked of it. A result is
/// named after its file is made, which asked.
pub(crate) fn known() -> Vec<&'static str> {
    WRITABLE.with_borrow(Clone::clone).unwrap_or_default()
}
