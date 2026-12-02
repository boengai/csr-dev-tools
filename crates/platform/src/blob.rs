//! A browser `Blob` of some bytes, for the calls that take one.

use js_sys::{Array, Uint8Array};
use web_sys::{Blob, BlobPropertyBag};

use crate::Error;

/// A `Blob` holding `bytes`, of `mime_type`.
pub(crate) fn from_bytes(bytes: &[u8], mime_type: &str) -> Result<Blob, Error> {
    let parts = Array::of1(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(mime_type);
    Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(Error::thrown("Blob"))
}
