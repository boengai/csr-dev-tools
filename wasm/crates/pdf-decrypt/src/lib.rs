use wasm_bindgen::prelude::*;

/// Rewrite a PDF without its encryption. Throws when the file is unreadable,
/// needs a password, has a stream lopdf would decrypt with the wrong filter (an
/// embedded file under `/EFF` included), or has content it could not decrypt.
#[wasm_bindgen]
pub fn decrypt_pdf(bytes: &[u8]) -> Result<Vec<u8>, JsError> {
    logic_pdf_decrypt::decrypt(bytes).map_err(|e| JsError::new(&e.to_string()))
}

// `JsError::new` panics off wasm32, so only the success path runs natively.
// logic-pdf-decrypt's tests cover what is refused.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_decrypted_pdf() {
        let input = include_bytes!("../../../../src/test/fixtures/pdf/aes-128.pdf");
        let golden = include_bytes!(
            "../../../../crates/logic/pdf-decrypt/tests/fixtures/golden/aes-128.pdf"
        );
        let out = decrypt_pdf(input).expect("fixture should decrypt");
        assert!(out == golden, "{}", String::from_utf8_lossy(&out));
    }
}
