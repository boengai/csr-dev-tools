//! The wasm-pack package React imports as `number-base`: one export per
//! `logic-number-base` function (ADR-0035 §5).

use wasm_bindgen::prelude::*;

/// Convert a number string from one base to another (bases 2-36).
/// Returns lowercase. Throws on invalid input.
#[wasm_bindgen]
pub fn convert_base(value: &str, from_base: u32, to_base: u32) -> Result<String, JsError> {
    logic_number_base::convert_base(value, from_base, to_base).map_err(|e| JsError::new(&e))
}

/// Check if a string is valid for a given base.
#[wasm_bindgen]
pub fn is_valid_for_base(value: &str, base: u32) -> bool {
    logic_number_base::is_valid_for_base(value, base)
}

// Only the success path of `convert_base`: `JsError::new` panics off wasm32.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_base_passes_both_bases_on_in_order() {
        assert_eq!(convert_base("ff", 16, 2).unwrap(), "11111111");
    }

    #[test]
    fn is_valid_for_base_passes_the_base_on() {
        assert!(is_valid_for_base("ff", 16));
        assert!(!is_valid_for_base("ff", 15));
    }
}
