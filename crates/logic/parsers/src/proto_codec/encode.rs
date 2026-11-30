//! A JSON message to wire bytes. A value of the wrong JSON type is mostly
//! written as zero or as nothing, not refused.

use serde_json::Value;

use super::Types;
use super::wire::{
    WIRE_32BIT, WIRE_64BIT, WIRE_LENGTH_DELIMITED, WIRE_VARINT, encode_tag, encode_varint,
    encode_zigzag32, encode_zigzag64,
};
use crate::bits::low_u32;
use crate::proto_schema::{ProtobufFieldInfo, ProtobufMessageInfo};

/// Writes the fields in the schema's order. Missing and `null` ones are left
/// out, as is a repeated field that is not an array.
pub(super) fn encode_message(
    json: &Value,
    message: &ProtobufMessageInfo,
    types: &Types<'_>,
) -> Result<Vec<u8>, String> {
    let object = json
        .as_object()
        .ok_or("Expected JSON object for message encoding")?;

    let mut buf = Vec::new();
    for field in &message.fields {
        let Some(value) = object.get(&field.name).filter(|value| !value.is_null()) else {
            continue;
        };
        if field.rule.as_deref() != Some("repeated") {
            encode_field(&mut buf, field, value, types)?;
        } else if let Value::Array(items) = value {
            for item in items {
                encode_field(&mut buf, field, item, types)?;
            }
        }
    }
    Ok(buf)
}

fn encode_field(
    buf: &mut Vec<u8>,
    field: &ProtobufFieldInfo,
    value: &Value,
    types: &Types<'_>,
) -> Result<(), String> {
    let type_name = field.resolved_type_name.as_deref();
    match field.resolved_kind.as_str() {
        "message" => {
            if let Some(message) = types.message(type_name) {
                let encoded = encode_message(value, message, types)?;
                length_delimited(buf, field.id, &encoded);
            }
        }
        "enum" => {
            let number = i64::from(enum_number(value, types, type_name));
            varint(buf, field.id, number.cast_unsigned());
        }
        _ => encode_scalar(buf, field.id, &field.field_type, value),
    }
    Ok(())
}

fn varint(buf: &mut Vec<u8>, id: u32, value: u64) {
    encode_tag(id, WIRE_VARINT, buf);
    encode_varint(value, buf);
}

fn length_delimited(buf: &mut Vec<u8>, id: u32, data: &[u8]) {
    encode_tag(id, WIRE_LENGTH_DELIMITED, buf);
    encode_varint(data.len() as u64, buf);
    buf.extend_from_slice(data);
}

fn fixed32(buf: &mut Vec<u8>, id: u32, bytes: [u8; 4]) {
    encode_tag(id, WIRE_32BIT, buf);
    buf.extend_from_slice(&bytes);
}

fn fixed64(buf: &mut Vec<u8>, id: u32, bytes: [u8; 8]) {
    encode_tag(id, WIRE_64BIT, buf);
    buf.extend_from_slice(&bytes);
}

/// An integer too wide for its type keeps its low bits. A type that is not a
/// scalar writes nothing.
fn encode_scalar(buf: &mut Vec<u8>, id: u32, type_name: &str, value: &Value) {
    match type_name {
        "string" => match value.as_str() {
            Some(text) => length_delimited(buf, id, text.as_bytes()),
            // Other values are their JSON, without any quotes.
            None => length_delimited(buf, id, value.to_string().replace('"', "").as_bytes()),
        },
        // The string's own bytes: it is not read as base64.
        "bytes" => length_delimited(buf, id, value.as_str().unwrap_or_default().as_bytes()),
        "bool" => varint(buf, id, value.as_bool().unwrap_or_default().into()),
        "int32" | "int64" | "uint32" | "uint64" => varint(buf, id, unsigned(value)),
        "sint32" => {
            let low = low_u32(signed(value).cast_unsigned()).cast_signed();
            varint(buf, id, encode_zigzag32(low));
        }
        "sint64" => varint(buf, id, encode_zigzag64(signed(value))),
        "fixed32" => fixed32(buf, id, low_u32(unsigned(value)).to_le_bytes()),
        "fixed64" | "sfixed64" => fixed64(buf, id, unsigned(value).to_le_bytes()),
        "sfixed32" => fixed32(
            buf,
            id,
            low_u32(signed(value).cast_unsigned()).to_le_bytes(),
        ),
        "float" => {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a float field holds the nearest f32, and std has no other conversion"
            )]
            let float = value.as_f64().unwrap_or_default() as f32;
            fixed32(buf, id, float.to_le_bytes());
        }
        "double" => fixed64(buf, id, value.as_f64().unwrap_or_default().to_le_bytes()),
        _ => {}
    }
}

/// A number or a numeric string, with a negative number in two's complement.
fn unsigned(value: &Value) -> u64 {
    match value {
        Value::Number(number) => number
            .as_u64()
            .or_else(|| number.as_i64().map(i64::cast_unsigned))
            .unwrap_or_default(),
        Value::String(text) => text.parse().unwrap_or_default(),
        Value::Bool(boolean) => (*boolean).into(),
        _ => 0,
    }
}

fn signed(value: &Value) -> i64 {
    match value {
        Value::Number(number) => number.as_i64().unwrap_or_default(),
        Value::String(text) => text.parse().unwrap_or_default(),
        _ => 0,
    }
}

/// An integer, cut to 32 bits, or the number of a named value. Anything else
/// is 0.
fn enum_number(value: &Value, types: &Types<'_>, type_name: Option<&str>) -> i32 {
    if let Some(number) = value.as_i64() {
        return low_u32(number.cast_unsigned()).cast_signed();
    }
    let Some(name) = value.as_str() else {
        return 0;
    };
    types
        .enums(type_name)
        .find_map(|e| e.values.get(name))
        .copied()
        .unwrap_or_default()
}
