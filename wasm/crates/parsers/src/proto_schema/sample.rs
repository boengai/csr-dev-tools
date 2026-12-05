use super::types::*;
use crate::limits;
use serde_json::{Map, Value};
use std::collections::HashSet;

const SCALAR_DEFAULTS: &[(&str, fn() -> Value)] = &[
    ("bool", || Value::Bool(false)),
    ("bytes", || Value::String(String::new())),
    ("double", || Value::Number(0.into())),
    ("fixed32", || Value::Number(0.into())),
    ("fixed64", || Value::String("0".into())),
    ("float", || Value::Number(0.into())),
    ("int32", || Value::Number(0.into())),
    ("int64", || Value::String("0".into())),
    ("sfixed32", || Value::Number(0.into())),
    ("sfixed64", || Value::String("0".into())),
    ("sint32", || Value::Number(0.into())),
    ("sint64", || Value::String("0".into())),
    ("string", || Value::String(String::new())),
    ("uint32", || Value::Number(0.into())),
    ("uint64", || Value::String("0".into())),
];

fn scalar_default(type_name: &str) -> Value {
    for (name, default_fn) in SCALAR_DEFAULTS {
        if *name == type_name {
            return default_fn();
        }
    }
    Value::Null
}

/// The sample of `message`, or `too_large` as soon as what has been generated
/// is certain to print past the output limit. Nested messages are expanded in
/// full, so a few messages that each hold many fields of the next one ask for a
/// tree exponential in their number: the tree is counted while it is built. A
/// chain of messages, each with a field of the next, is followed no deeper than
/// the parsers' limit on nesting, so the recursion cannot run the stack out.
pub fn generate_sample_json(
    message: &ProtobufMessageInfo,
    all_messages: &[ProtobufMessageInfo],
    all_enums: &[ProtobufEnumInfo],
) -> Result<Value, String> {
    let ctx = Context {
        messages: collect_all_messages(all_messages),
        enums: collect_all_enums(all_messages, all_enums),
    };
    let mut visited = HashSet::new();
    let mut written = 0usize;
    generate_sample_inner(message, &ctx, &mut visited, &mut written, 0)
}

struct Context<'a> {
    messages: Vec<&'a ProtobufMessageInfo>,
    enums: Vec<&'a ProtobufEnumInfo>,
}

/// The least a field takes when printed at `depth`: its indent, the quoted
/// name, `: `, a value of one byte, and the comma and newline.
fn field_bytes(name: &str, depth: usize) -> usize {
    2 * (depth + 1) + name.len() + 2 + 2 + 1 + 2
}

fn generate_sample_inner(
    message: &ProtobufMessageInfo,
    ctx: &Context,
    visited: &mut HashSet<String>,
    written: &mut usize,
    depth: usize,
) -> Result<Value, String> {
    visited.insert(message.full_name.clone());

    let mut result = Map::new();

    for field in &message.fields {
        *written = written.saturating_add(field_bytes(&field.name, depth));
        limits::check_output(*written)?;

        let value = if field.is_map {
            Value::Object(Map::new())
        } else if field.resolved_kind == "enum" {
            if let Some(enum_info) = ctx
                .enums
                .iter()
                .find(|e| Some(&e.full_name) == field.resolved_type_name.as_ref())
            {
                // Find the enum variant with the lowest numeric value (typically 0 = default)
                let default_key = enum_info
                    .values
                    .iter()
                    .min_by_key(|(_k, v)| *v)
                    .map(|(k, _v)| k.clone());
                match default_key {
                    Some(k) => Value::String(k),
                    None => Value::String(String::new()),
                }
            } else {
                Value::String(String::new())
            }
        } else if field.resolved_kind == "message" {
            if let Some(nested_msg) = ctx
                .messages
                .iter()
                .find(|m| Some(&m.full_name) == field.resolved_type_name.as_ref())
            {
                if visited.contains(&nested_msg.full_name) {
                    Value::Object(Map::new())
                } else {
                    // A chain of messages, each with a field of the next, is
                    // followed no deeper than the parsers' limit on nesting.
                    limits::check_depth(depth + 1)?;
                    let mut new_visited = visited.clone();
                    generate_sample_inner(nested_msg, ctx, &mut new_visited, written, depth + 1)?
                }
            } else {
                Value::Object(Map::new())
            }
        } else {
            scalar_default(&field.field_type)
        };

        let final_value = if field.rule.as_deref() == Some("repeated") {
            Value::Array(vec![value])
        } else {
            value
        };

        result.insert(field.name.clone(), final_value);
    }

    Ok(Value::Object(result))
}

fn collect_all_messages(messages: &[ProtobufMessageInfo]) -> Vec<&ProtobufMessageInfo> {
    let mut result = Vec::new();
    for msg in messages {
        result.push(msg);
        result.extend(collect_all_messages(&msg.nested_messages));
    }
    result
}

fn collect_all_enums<'a>(
    messages: &'a [ProtobufMessageInfo],
    top_enums: &'a [ProtobufEnumInfo],
) -> Vec<&'a ProtobufEnumInfo> {
    let mut result: Vec<&ProtobufEnumInfo> = top_enums.iter().collect();
    for msg in messages {
        for e in &msg.nested_enums {
            result.push(e);
        }
        result.extend(collect_all_enums(&msg.nested_messages, &[]));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn field(
        name: &str,
        kind: &str,
        type_name: Option<&str>,
        rule: Option<&str>,
    ) -> ProtobufFieldInfo {
        serde_json::from_value(json!({
            "description": null,
            "id": 1,
            "isMap": false,
            "name": name,
            "resolvedKind": kind,
            "resolvedTypeName": type_name,
            "rule": rule,
            "type": if kind == "message" { type_name.unwrap() } else { "string" },
        }))
        .unwrap()
    }

    fn message(name: &str, fields: Vec<ProtobufFieldInfo>) -> ProtobufMessageInfo {
        ProtobufMessageInfo {
            fields,
            full_name: name.to_string(),
            name: name.to_string(),
            nested_enums: vec![],
            nested_messages: vec![],
            oneofs: vec![],
        }
    }

    #[test]
    fn a_small_schema_is_sampled_as_before() {
        let inner = message("Inner", vec![field("s", "scalar", None, None)]);
        let outer = message(
            "Outer",
            vec![
                field("id", "scalar", None, None),
                field("inner", "message", Some("Inner"), Some("repeated")),
                field("self_ref", "message", Some("Outer"), None),
            ],
        );
        let all = vec![inner, outer.clone()];
        assert_eq!(
            generate_sample_json(&outer, &all, &[]).unwrap(),
            json!({"id": "", "inner": [{"s": ""}], "self_ref": {}})
        );
    }

    #[test]
    fn a_fan_out_of_messages_is_refused_before_the_tree_is_built() {
        // M0 has 10 fields of M1, M1 has 10 of M2, ...: 10^12 leaves from 13
        // small messages, with no cycle for `visited` to stop.
        let depth = 12;
        let mut all = Vec::new();
        for level in 0..depth {
            let next = format!("M{}", level + 1);
            let fields = (0..10)
                .map(|i| field(&format!("f{i}"), "message", Some(&next), None))
                .collect();
            all.push(message(&format!("M{level}"), fields));
        }
        all.push(message(
            &format!("M{depth}"),
            vec![field("leaf", "scalar", None, None)],
        ));
        let root = all[0].clone();
        assert_eq!(
            generate_sample_json(&root, &all, &[]),
            Err("Output is too large (more than 64 MiB)".to_string())
        );
    }
}
