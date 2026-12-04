//! A sample message: every field at its default, with nested messages filled
//! in.

use std::collections::HashSet;

use serde_json::{Map, Value};

use super::types::{ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo};
use super::{flat_enums, flat_messages};
use crate::limits;

struct Types<'a> {
    messages: Vec<&'a ProtobufMessageInfo>,
    enums: Vec<&'a ProtobufEnumInfo>,
}

/// The sample of `message`, or `too_large` as soon as what has been generated
/// is certain to print past the output limit. Nested messages are expanded in
/// full, so a few messages that each hold many fields of the next one ask for a
/// tree exponential in their number: the tree is counted while it is built. A
/// chain of messages, each with a field of the next, is followed no deeper than
/// the parsers' limit on nesting, so the recursion cannot run the stack out.
pub(super) fn generate_sample_json(
    message: &ProtobufMessageInfo,
    all_messages: &[ProtobufMessageInfo],
    top_enums: &[ProtobufEnumInfo],
) -> Result<Value, String> {
    let types = Types {
        messages: flat_messages(all_messages),
        enums: flat_enums(all_messages, top_enums),
    };
    sample_message(message, &types, &HashSet::new(), &mut Budget::default())
}

/// What the tree so far takes when printed, as the least it can.
#[derive(Default)]
struct Budget {
    written: usize,
    depth: usize,
}

impl Budget {
    /// A field takes at least its indent, the quoted name, `: `, a value of one
    /// byte, and the comma and newline.
    fn field(&mut self, name: &str) -> Result<(), String> {
        let bytes = 2 * (self.depth + 1) + name.len() + 2 + 2 + 1 + 2;
        self.written = self.written.saturating_add(bytes);
        limits::check_output(self.written)
    }
}

/// `ancestors` holds the messages that this one is inside.
fn sample_message(
    message: &ProtobufMessageInfo,
    types: &Types<'_>,
    ancestors: &HashSet<&str>,
    budget: &mut Budget,
) -> Result<Value, String> {
    let mut ancestors = ancestors.clone();
    ancestors.insert(&message.full_name);

    let mut result = Map::new();
    for field in &message.fields {
        budget.field(&field.name)?;
        let mut value = sample_field(field, types, &ancestors, budget)?;
        if field.rule.as_deref() == Some("repeated") {
            value = Value::Array(vec![value]);
        }
        result.insert(field.name.clone(), value);
    }
    Ok(Value::Object(result))
}

fn sample_field(
    field: &ProtobufFieldInfo,
    types: &Types<'_>,
    ancestors: &HashSet<&str>,
    budget: &mut Budget,
) -> Result<Value, String> {
    let type_name = field.resolved_type_name.as_ref();
    Ok(if field.is_map {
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
        let inner = types
            .messages
            .iter()
            .find(|m| Some(&m.full_name) == type_name)
            .filter(|m| !ancestors.contains(m.full_name.as_str()));
        match inner {
            Some(m) => {
                budget.depth += 1;
                let value = limits::check_depth(budget.depth)
                    .and_then(|()| sample_message(m, types, ancestors, budget));
                budget.depth -= 1;
                value?
            }
            None => Value::Object(Map::new()),
        }
    } else {
        scalar_default(&field.field_type)
    })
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
