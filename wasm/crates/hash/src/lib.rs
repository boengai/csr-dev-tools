//! The JavaScript export React calls. The digest is `logic-hash`'s
//! (ADR-0035 §5).

use wasm_bindgen::prelude::*;

/// Compute the MD5 hash of a UTF-8 string, returned as lowercase hex.
#[wasm_bindgen]
pub fn md5(input: &str) -> String {
    logic_hash::md5(input)
}
