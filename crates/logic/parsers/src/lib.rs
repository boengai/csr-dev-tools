//! The XML, TOML, YAML and Protocol Buffers work of the `parsers` crate. Text
//! goes in and text comes out, and an error is its message.

mod bits;
mod cursor;
mod json;
mod limits;
mod proto_codec;
mod proto_schema;
mod toml_parser;
mod xml;
mod yaml;

pub use proto_codec::{decode_protobuf, detect_protobuf_format, encode_protobuf};
pub use proto_schema::{
    Detail, Entry, EntryKind, OneofInfo, ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo,
    ProtobufSchemaInfo, SchemaError, detail, entries, generate_sample_json_from_schema, is_blank,
    parse_protobuf_schema, read_schema,
};
pub use toml_parser::{get_toml_parse_error, json_to_toml, toml_to_json};
pub use xml::{get_xml_parse_error, json_to_xml, xml_to_json};
pub use yaml::{format_yaml, get_yaml_parse_error, json_to_yaml, yaml_to_json};
