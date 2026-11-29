use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn json_to_csv(input: &str) -> Result<String, JsError> {
    logic_csv::json_to_csv(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn csv_to_json(input: &str, indent: u32) -> Result<String, JsError> {
    logic_csv::csv_to_json(input, indent).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_csv_parse_error(input: &str) -> Option<String> {
    logic_csv::validate_csv(input)
}
