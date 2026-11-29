use wasm_bindgen::prelude::*;

// -- XML --

#[wasm_bindgen]
pub fn xml_to_json(input: &str) -> Result<String, JsError> {
    logic_parsers::xml_to_json(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn json_to_xml(input: &str) -> Result<String, JsError> {
    logic_parsers::json_to_xml(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_xml_parse_error(input: &str) -> Option<String> {
    logic_parsers::get_xml_parse_error(input)
}

// -- TOML --

#[wasm_bindgen]
pub fn toml_to_json(input: &str) -> Result<String, JsError> {
    logic_parsers::toml_to_json(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn json_to_toml(input: &str) -> Result<String, JsError> {
    logic_parsers::json_to_toml(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_toml_parse_error(input: &str) -> Option<String> {
    logic_parsers::get_toml_parse_error(input)
}

// ── YAML ──

#[wasm_bindgen]
pub fn yaml_to_json(input: &str, indent: u32) -> Result<String, JsError> {
    logic_parsers::yaml_to_json(input, indent).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn json_to_yaml(input: &str) -> Result<String, JsError> {
    logic_parsers::json_to_yaml(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn format_yaml(input: &str, indent: u32, sort_keys: bool) -> Result<String, JsError> {
    logic_parsers::format_yaml(input, indent, sort_keys).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn get_yaml_parse_error(input: &str) -> Option<String> {
    logic_parsers::get_yaml_parse_error(input)
}

// ── Protobuf Schema ──

#[wasm_bindgen]
pub fn parse_protobuf_schema(input: &str) -> Result<String, JsError> {
    logic_parsers::parse_protobuf_schema(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn generate_sample_json_from_schema(
    schema_json: &str,
    message_name: &str,
) -> Result<String, JsError> {
    logic_parsers::generate_sample_json_from_schema(schema_json, message_name)
        .map_err(|e| JsError::new(&e))
}

// ── Protobuf Codec ──

#[wasm_bindgen]
pub fn encode_protobuf(
    schema_input: &str,
    message_type_name: &str,
    json_string: &str,
    output_format: &str,
) -> String {
    logic_parsers::encode_protobuf(schema_input, message_type_name, json_string, output_format)
}

#[wasm_bindgen]
pub fn decode_protobuf(
    schema_input: &str,
    message_type_name: &str,
    input: &str,
    input_format: &str,
) -> String {
    logic_parsers::decode_protobuf(schema_input, message_type_name, input, input_format)
}

#[wasm_bindgen]
pub fn detect_protobuf_format(input: &str) -> String {
    logic_parsers::detect_protobuf_format(input)
}
