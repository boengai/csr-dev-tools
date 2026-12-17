//! The wasm-pack package React imports as `json-tools`: one export per
//! `logic-json-tools` function (ADR-0035 §5).

use logic_json_tools::JsonToTsOptions;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn format_json(input: &str, indent: u32) -> Result<String, JsError> {
    logic_json_tools::format_json(input, indent).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_json_parse_error(input: &str) -> Option<String> {
    logic_json_tools::get_json_parse_error(input)
}

#[wasm_bindgen]
pub fn json_to_typescript(
    json: &str,
    use_interface: bool,
    optional_properties: bool,
    root_name: &str,
) -> Result<String, JsError> {
    let options = JsonToTsOptions {
        optional_properties,
        root_name: root_name.to_string(),
        use_interface,
    };
    logic_json_tools::json_to_typescript(json, &options).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn deep_sort_json(input: &str) -> Result<String, JsError> {
    logic_json_tools::deep_sort_json(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn normalize_json(input: &str) -> Result<String, JsError> {
    logic_json_tools::normalize_json(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_json_diff_error(input: &str, label: &str) -> Option<String> {
    logic_json_tools::get_json_diff_error(input, label)
}

// Only the success paths and the `Option`s: `JsError::new` panics off wasm32.
#[cfg(test)]
mod tests {
    use super::*;

    const KEY_ERROR: &str = "key must be a string at line 1 column 2";

    #[test]
    fn format_json_passes_the_indent_on() {
        assert_eq!(format_json("[1]", 4).unwrap(), "[\n    1\n]");
    }

    #[test]
    fn get_json_parse_error_reports_the_message() {
        assert_eq!(get_json_parse_error("{x}").unwrap(), KEY_ERROR);
    }

    // The two flags differ, so swapping them changes the output.
    #[test]
    fn json_to_typescript_passes_each_option_on() {
        assert_eq!(
            json_to_typescript(r#"{"a":1}"#, false, true, "Reply").unwrap(),
            "type Reply = {\n  a?: number\n}"
        );
    }

    #[test]
    fn deep_sort_json_is_compact() {
        assert_eq!(
            deep_sort_json(r#"{"b":[2,1],"a":0}"#).unwrap(),
            r#"{"a":0,"b":[1,2]}"#
        );
    }

    #[test]
    fn normalize_json_is_indented() {
        assert_eq!(
            normalize_json(r#"{"b":2,"a":1}"#).unwrap(),
            "{\n  \"a\": 1,\n  \"b\": 2\n}"
        );
    }

    #[test]
    fn get_json_diff_error_puts_the_label_first() {
        assert_eq!(
            get_json_diff_error("{x}", "Modified").unwrap(),
            "Modified JSON is invalid: key must be a string at line 1 column 2"
        );
    }
}
