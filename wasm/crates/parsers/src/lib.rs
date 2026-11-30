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

// One known answer per export. Only the success paths and the `Option`s:
// `JsError` cannot be made off wasm32. The logic crate has the rest.
#[cfg(test)]
mod tests {
    use super::*;

    const SCHEMA: &str = "message A { int32 n = 1; }";

    #[test]
    fn converts_xml_to_json_and_back() {
        assert_eq!(
            xml_to_json("<a><b>1</b></a>").ok().as_deref(),
            Some("{\n  \"a\": {\n    \"b\": 1\n  }\n}")
        );
        assert_eq!(
            json_to_xml(r#"{"a":{"b":1}}"#).ok().as_deref(),
            Some("<a>\n  <b>1</b>\n</a>\n")
        );
        assert_eq!(get_xml_parse_error("<a/>"), None);
        assert_eq!(
            get_xml_parse_error("<a>").as_deref(),
            Some("Unclosed tag <a>")
        );
    }

    #[test]
    fn converts_toml_to_json_and_back() {
        assert_eq!(
            toml_to_json("a = 1").ok().as_deref(),
            Some("{\n  \"a\": 1\n}")
        );
        assert_eq!(json_to_toml(r#"{"a":1}"#).ok().as_deref(), Some("a = 1\n"));
        assert_eq!(get_toml_parse_error("a = 1"), None);
        assert_eq!(get_toml_parse_error("").as_deref(), Some("Empty input"));
    }

    #[test]
    fn converts_and_formats_yaml() {
        assert_eq!(
            yaml_to_json("a: 1", 4).ok().as_deref(),
            Some("{\n    \"a\": 1\n}")
        );
        assert_eq!(
            json_to_yaml(r#"{"b":{"a":1}}"#).ok().as_deref(),
            Some("b:\n  a: 1\n")
        );
        assert_eq!(
            format_yaml("b:\n  c: 2\na: 1", 3, true).ok().as_deref(),
            Some("a: 1\nb:\n   c: 2\n")
        );
        assert_eq!(
            format_yaml("b: 2\na: 1", 2, false).ok().as_deref(),
            Some("b: 2\na: 1\n")
        );
        assert_eq!(get_yaml_parse_error("a: 1"), None);
        assert_eq!(get_yaml_parse_error("").as_deref(), Some("Empty input"));
    }

    #[test]
    fn parses_a_schema_and_makes_a_sample() {
        let parsed = parse_protobuf_schema("message A {}").ok();
        assert_eq!(
            parsed.as_deref(),
            Some(
                r#"{"schema":{"enums":[],"messages":[{"fields":[],"fullName":".A","name":"A","nestedEnums":[],"nestedMessages":[],"oneofs":[]}],"package":null,"syntax":null},"success":true}"#
            )
        );
        let schema = r#"{"enums":[],"messages":[{"fields":[],"fullName":".A","name":"A","nestedEnums":[],"nestedMessages":[],"oneofs":[]}],"package":null,"syntax":null}"#;
        assert_eq!(
            generate_sample_json_from_schema(schema, "A")
                .ok()
                .as_deref(),
            Some("{}")
        );
    }

    #[test]
    fn encodes_decodes_and_detects_protobuf() {
        assert_eq!(
            encode_protobuf(SCHEMA, "A", r#"{"n":150}"#, "hex"),
            r#"{"output":"089601","success":true}"#
        );
        assert_eq!(
            decode_protobuf(SCHEMA, "A", "CJYB", "base64"),
            r#"{"output":"{\n  \"n\": 150\n}","success":true}"#
        );
        assert_eq!(detect_protobuf_format("CJYB"), "base64");
    }
}
