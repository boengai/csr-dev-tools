use wasm_bindgen::prelude::*;

/// Hash a password using bcrypt with the specified cost factor (4–31).
/// A random 16-byte salt is generated automatically.
/// Returns a 60-character bcrypt hash string in $2b$ format.
#[wasm_bindgen]
pub fn hash_password(password: &str, rounds: u32) -> Result<String, JsError> {
    let cost = logic_bcrypt::Cost::new(rounds).map_err(|e| JsError::new(&e.to_string()))?;
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|e| JsError::new(&format!("RNG error: {e}")))?;
    Ok(logic_bcrypt::hash_password(
        password.as_bytes(),
        cost,
        &salt,
    ))
}

/// Verify a password against a bcrypt hash string.
/// Returns true if the password matches, false otherwise.
#[wasm_bindgen]
pub fn verify_password(password: &str, hash: &str) -> bool {
    logic_bcrypt::verify_password(password.as_bytes(), hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hash_gets_its_own_salt_and_verifies() {
        // `JsError` has no `Debug`, so `unwrap` needs the `Option`.
        let first = hash_password("password", 4).ok().unwrap();
        let second = hash_password("password", 4).ok().unwrap();

        assert_ne!(first, second);
        assert!(first.starts_with("$2b$04$"));
        assert!(verify_password("password", &first));
        assert!(verify_password("password", &second));
        assert!(!verify_password("Password", &first));
    }
}
