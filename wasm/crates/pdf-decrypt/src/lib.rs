use wasm_bindgen::prelude::*;

/// Rewrite a PDF without its encryption. Throws when the file is unreadable,
/// needs a password, has a stream lopdf would decrypt with the wrong filter (an
/// embedded file under `/EFF` included), or has content it could not decrypt.
#[wasm_bindgen]
pub fn decrypt_pdf(bytes: &[u8]) -> Result<Vec<u8>, JsError> {
    logic_pdf_decrypt::decrypt(bytes).map_err(|e| JsError::new(&e.to_string()))
}
