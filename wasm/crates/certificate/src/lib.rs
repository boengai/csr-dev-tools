use wasm_bindgen::prelude::*;

/// Parse a PEM-encoded X.509 certificate and return a serialized CertificateDecodedDto as JSON, or Err(JsError) on parse failure.
#[wasm_bindgen]
#[expect(
    clippy::doc_markdown,
    reason = "wasm-pack copies this comment into the .d.ts React builds against, so it stays as it was"
)]
pub fn parse_pem_certificate(pem: &str) -> Result<String, JsError> {
    let dto = logic_certificate::decode_pem(pem).map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&dto).map_err(|e| JsError::new(&e.to_string()))
}

// `JsError::new` panics off wasm32, so only the success path runs natively.
// logic-certificate's tests cover what is refused.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_decoded_certificate_as_json() {
        let pem = include_str!("../../../../crates/logic/certificate/tests/fixtures/ed25519.pem");
        let json = parse_pem_certificate(pem).expect("fixture should parse");
        assert_eq!(
            json,
            concat!(
                r#"{"subject":"CN=ed25519","issuer":"CN=ed25519","serialNumber":"0a","#,
                r#""notBefore":"2025-01-01T00:00:00.000Z","notAfter":"2035-01-01T00:00:00.000Z","#,
                r#""signatureAlgorithm":"Ed25519","publicKeyAlgorithm":"Ed25519","#,
                r#""publicKeySize":256,"extensions":[]}"#,
            )
        );
    }
}
