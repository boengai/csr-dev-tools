//! The wasm-pack package React imports as `csv`: one export per `logic-csv`
//! function (ADR-0035 §5).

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

// Only the success paths and the `Option`: `JsError::new` panics off wasm32.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_to_csv_returns_the_table() {
        assert_eq!(
            json_to_csv(r#"[{"b":2,"a":"x,y"}]"#).unwrap(),
            "a,b\n\"x,y\",2"
        );
    }

    #[test]
    fn csv_to_json_passes_the_indent_on() {
        assert_eq!(
            csv_to_json("a\n1", 4).unwrap(),
            "[\n    {\n        \"a\": \"1\"\n    }\n]"
        );
    }

    #[test]
    fn get_csv_parse_error_reports_the_message() {
        assert_eq!(
            get_csv_parse_error("\"a").unwrap(),
            "Unterminated quoted field"
        );
        assert_eq!(get_csv_parse_error("a"), None);
    }
}
