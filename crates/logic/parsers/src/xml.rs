//! XML to JSON and back.

mod builder;
mod parser;

use crate::json;

pub fn xml_to_json(input: &str) -> Result<String, String> {
    json::to_pretty(&parser::parse(input)?)
}

pub fn json_to_xml(input: &str) -> Result<String, String> {
    Ok(builder::build(&json::parse_document(input)?))
}

pub fn get_xml_parse_error(input: &str) -> Option<String> {
    parser::parse(input).err()
}
