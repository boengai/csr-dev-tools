//! YAML to JSON and back, for the subset of YAML the converters read.

mod emitter;
mod parser;

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};

use crate::{json, limits};
use emitter::EmitOptions;

/// JSON indented by `indent` spaces.
pub fn yaml_to_json(input: &str, indent: u32) -> Result<String, String> {
    limits::check_indent(indent)?;
    let value = parser::yaml_to_value(input)?;
    let indent = " ".repeat(indent as usize);
    let formatter = PrettyFormatter::with_indent(indent.as_bytes());
    let mut out = Vec::new();
    value
        .serialize(&mut Serializer::with_formatter(&mut out, formatter))
        .map_err(|e| e.to_string())?;
    String::from_utf8(out).map_err(|e| e.to_string())
}

pub fn json_to_yaml(input: &str) -> Result<String, String> {
    let options = EmitOptions {
        indent: 2,
        sort_keys: false,
    };
    Ok(emitter::value_to_yaml(
        &json::parse_document(input)?,
        &options,
    ))
}

pub fn format_yaml(input: &str, indent: u32, sort_keys: bool) -> Result<String, String> {
    limits::check_indent(indent)?;
    let options = EmitOptions {
        indent: indent as usize,
        sort_keys,
    };
    Ok(emitter::value_to_yaml(
        &parser::yaml_to_value(input)?,
        &options,
    ))
}

pub fn get_yaml_parse_error(input: &str) -> Option<String> {
    parser::yaml_to_value(input).err()
}
