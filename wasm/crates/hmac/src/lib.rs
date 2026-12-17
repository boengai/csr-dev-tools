//! React's `wasm/pkg/hmac`: the JavaScript exports over `logic-hmac`
//! (ADR-0035 §5).

use wasm_bindgen::prelude::*;

/// Compute HMAC-SHA256 of `message` with `key`, returned as lowercase hex.
#[wasm_bindgen]
pub fn hmac_sha256(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha256(key, message)
}

/// Compute HMAC-SHA384 of `message` with `key`, returned as lowercase hex.
#[wasm_bindgen]
pub fn hmac_sha384(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha384(key, message)
}

/// Compute HMAC-SHA512 of `message` with `key`, returned as lowercase hex.
#[wasm_bindgen]
pub fn hmac_sha512(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha512(key, message)
}

/// Compute HMAC-SHA256 of `message` with `key`, returned as base64.
#[wasm_bindgen]
pub fn hmac_sha256_base64(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha256_base64(key, message)
}

/// Compute HMAC-SHA384 of `message` with `key`, returned as base64.
#[wasm_bindgen]
pub fn hmac_sha384_base64(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha384_base64(key, message)
}

/// Compute HMAC-SHA512 of `message` with `key`, returned as base64.
#[wasm_bindgen]
pub fn hmac_sha512_base64(key: &str, message: &str) -> String {
    logic_hmac::hmac_sha512_base64(key, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    // One known answer per export, so none can reach the wrong digest or
    // encoding. React's specs check no SHA-384 or SHA-512 value.
    #[test]
    fn hex_exports() {
        assert_eq!(
            hmac_sha256("secret", "hello"),
            "88aab3ede8d3adf94d26ab90d3bafd4a2083070c3bcce9c014ee04a443847c0b"
        );
        assert_eq!(
            hmac_sha384("secret", "hello"),
            "7e1e620ca0068fd1fce00c1ad3f5c6dbb12874dd2fb9c26502d09d0d804f2c0ba1d921b9458416cba480417571001e18"
        );
        assert_eq!(
            hmac_sha512("secret", "hello"),
            "db1595ae88a62fd151ec1cba81b98c39df82daae7b4cb9820f446d5bf02f1dcfca6683d88cab3e273f5963ab8ec469a746b5b19086371239f67d1e5f99a79440"
        );
    }

    #[test]
    fn base64_exports() {
        assert_eq!(
            hmac_sha256_base64("secret", "hello"),
            "iKqz7ejTrflNJquQ07r9SiCDBww7zOnAFO4EpEOEfAs="
        );
        assert_eq!(
            hmac_sha384_base64("secret", "hello"),
            "fh5iDKAGj9H84Awa0/XG27EodN0vucJlAtCdDYBPLAuh2SG5RYQWy6SAQXVxAB4Y"
        );
        assert_eq!(
            hmac_sha512_base64("secret", "hello"),
            "2xWVroimL9FR7By6gbmMOd+C2q57TLmCD0RtW/AvHc/KZoPYjKs+Jz9ZY6uOxGmnRrWxkIY3Ejn2fR5fmaeUQA=="
        );
    }
}
