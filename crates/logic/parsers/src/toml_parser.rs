//! TOML to JSON and back, for the subset of TOML the converter reads.

mod emitter;
mod parser;

use crate::json;

pub fn toml_to_json(input: &str) -> Result<String, String> {
    json::to_pretty(&parser::toml_to_value(input)?)
}

pub fn json_to_toml(input: &str) -> Result<String, String> {
    emitter::value_to_toml(&json::parse_document(input)?)
}

pub fn get_toml_parse_error(input: &str) -> Option<String> {
    parser::toml_to_value(input).err()
}
