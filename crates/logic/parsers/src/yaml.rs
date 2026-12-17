//! YAML to JSON and back, for the subset of YAML the converters read.

mod emitter;
mod parser;

use crate::{json, limits};
use emitter::EmitOptions;

/// JSON indented by `indent` spaces.
pub fn yaml_to_json(input: &str, indent: u32) -> Result<String, String> {
    limits::check_indent(indent)?;
    let value = parser::yaml_to_value(input)?;
    json::to_pretty_with(&value, &" ".repeat(indent as usize))
}

pub fn json_to_yaml(input: &str) -> Result<String, String> {
    let options = EmitOptions {
        indent: 2,
        sort_keys: false,
        quote_reserved: true,
    };
    emitter::value_to_yaml(&json::parse_document(input)?, &options)
}

pub fn format_yaml(input: &str, indent: u32, sort_keys: bool) -> Result<String, String> {
    limits::check_indent(indent)?;
    let options = EmitOptions {
        indent: indent as usize,
        sort_keys,
        // The reader keeps no record of what was quoted: see `EmitOptions`.
        quote_reserved: false,
    };
    emitter::value_to_yaml(&parser::yaml_to_value(input)?, &options)
}

pub fn get_yaml_parse_error(input: &str) -> Option<String> {
    parser::yaml_to_value(input).err()
}
