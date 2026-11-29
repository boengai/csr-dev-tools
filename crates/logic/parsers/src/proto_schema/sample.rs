//! A sample message: every field at its default, with nested messages filled
//! in.

use std::collections::HashSet;

use serde_json::{Map, Value};

use super::types::{ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo};
use super::{flat_enums, flat_messages};

struct Types<'a> {
    messages: Vec<&'a ProtobufMessageInfo>,
    enums: Vec<&'a ProtobufEnumInfo>,
}

pub(super) fn generate_sample_json(
    message: &ProtobufMessageInfo,
    all_messages: &[ProtobufMessageInfo],
    top_enums: &[ProtobufEnumInfo],
) -> Value {
    let types = Types {
        messages: flat_messages(all_messages),
        enums: flat_enums(all_messages, top_enums),
    };
    sample_message(message, &types, &HashSet::new())
}

/// `ancestors` holds the messages that this one is inside.
fn sample_message(
    message: &ProtobufMessageInfo,
    types: &Types<'_>,
    ancestors: &HashSet<&str>,
) -> Value {
    let mut ancestors = ancestors.clone();
    ancestors.insert(&message.full_name);

    let mut result = Map::new();
    for field in &message.fields {
        let mut value = sample_field(field, types, &ancestors);
        if field.rule.as_deref() == Some("repeated") {
            value = Value::Array(vec![value]);
        }
        result.insert(field.name.clone(), value);
    }
    Value::Object(result)
}

fn sample_field(field: &ProtobufFieldInfo, types: &Types<'_>, ancestors: &HashSet<&str>) -> Value {
    let type_name = field.resolved_type_name.as_ref();
    if field.is_map {
        Value::Object(Map::new())
    } else if field.resolved_kind == "enum" {
        // The name with the lowest number, usually the one for 0.
        let default = types
            .enums
            .iter()
            .find(|e| Some(&e.full_name) == type_name)
            .and_then(|e| e.values.iter().min_by_key(|(_, number)| **number));
        Value::String(default.map_or_default(|(name, _)| name.clone()))
    } else if field.resolved_kind == "message" {
        // A message inside itself is left empty.
        types
            .messages
            .iter()
            .find(|m| Some(&m.full_name) == type_name)
            .filter(|m| !ancestors.contains(m.full_name.as_str()))
            .map_or_else(
                || Value::Object(Map::new()),
                |m| sample_message(m, types, ancestors),
            )
    } else {
        scalar_default(&field.field_type)
    }
}

/// A 64-bit integer is a string, as protobuf's JSON mapping writes it.
fn scalar_default(type_name: &str) -> Value {
    match type_name {
        "bool" => Value::Bool(false),
        "bytes" | "string" => Value::String(String::new()),
        "double" | "fixed32" | "float" | "int32" | "sfixed32" | "sint32" | "uint32" => {
            Value::from(0)
        }
        "fixed64" | "int64" | "sfixed64" | "sint64" | "uint64" => Value::from("0"),
        _ => Value::Null,
    }
}
