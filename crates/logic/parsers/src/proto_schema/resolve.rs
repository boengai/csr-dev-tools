//! Decides, once every type is known, whether a field's type is a scalar, a
//! message or an enum, and which one.

use super::types::{ProtobufFieldInfo, ProtobufMessageInfo, ProtobufSchemaInfo};
use super::{flat_enums, flat_messages};

const SCALARS: [&str; 15] = [
    "double", "float", "int32", "int64", "uint32", "uint64", "sint32", "sint64", "fixed32",
    "fixed64", "sfixed32", "sfixed64", "bool", "string", "bytes",
];

struct TypeNames {
    messages: Vec<String>,
    enums: Vec<String>,
}

pub(super) fn resolve_fields(schema: &mut ProtobufSchemaInfo) {
    let names = TypeNames {
        messages: flat_messages(&schema.messages)
            .into_iter()
            .map(|message| message.full_name.clone())
            .collect(),
        enums: flat_enums(&schema.messages, &schema.enums)
            .into_iter()
            .map(|enumeration| enumeration.full_name.clone())
            .collect(),
    };
    for message in &mut schema.messages {
        resolve_message(message, &names);
    }
}

fn resolve_message(message: &mut ProtobufMessageInfo, names: &TypeNames) {
    for field in &mut message.fields {
        resolve_field(field, &message.full_name, names);
    }
    for nested in &mut message.nested_messages {
        resolve_message(nested, names);
    }
}

/// A scalar, or a type that is not found, stays a scalar.
fn resolve_field(field: &mut ProtobufFieldInfo, parent: &str, names: &TypeNames) {
    if SCALARS.contains(&field.field_type.as_str()) {
        return;
    }
    for candidate in candidates(parent, &field.field_type) {
        let kind = if names.messages.contains(&candidate) {
            "message"
        } else if names.enums.contains(&candidate) {
            "enum"
        } else {
            continue;
        };
        field.resolved_kind = kind.to_string();
        field.resolved_type_name = Some(candidate);
        return;
    }
}

/// The full names `field_type` can mean inside `parent`, nearest first: nested
/// in `parent`, then in each scope outwards, then as written.
fn candidates(parent: &str, field_type: &str) -> Vec<String> {
    let scopes = std::iter::successors(Some(parent), |scope| {
        scope.rsplit_once('.').map(|(outer, _)| outer)
    });
    scopes
        .map(|scope| format!("{scope}.{field_type}"))
        .chain(std::iter::once(field_type.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_outwards_through_the_scopes() {
        assert_eq!(
            candidates(".pkg.Outer", "T"),
            [".pkg.Outer.T", ".pkg.T", ".T", "T"]
        );
        assert_eq!(
            candidates(".M", ".pkg.T"),
            [".M..pkg.T", "..pkg.T", ".pkg.T"]
        );
    }
}
