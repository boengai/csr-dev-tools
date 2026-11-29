//! The globals every wasm32 call starts from.

use crate::Error;

pub(crate) fn window() -> Result<web_sys::Window, Error> {
    web_sys::window().ok_or(Error::Unsupported)
}

pub(crate) fn document() -> Result<web_sys::Document, Error> {
    window()?.document().ok_or(Error::Unsupported)
}
