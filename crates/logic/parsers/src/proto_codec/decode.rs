//! Wire bytes to a JSON message. 64-bit integers are strings.

use serde_json::{Map, Number, Value};

use super::Types;
use super::text::base64_encode;
use super::wire::{WireReader, decode_zigzag32, decode_zigzag64};
use crate::bits::low_u32;
use crate::limits;
use crate::proto_schema::{ProtobufFieldInfo, ProtobufMessageInfo};

/// Every field starts at its default. Unknown fields are skipped.
pub(super) fn decode_message(
    data: &[u8],
    message: &ProtobufMessageInfo,
    types: &Types<'_>,
) -> Result<Value, String> {
    decode_message_at(data, message, types, 0)
}

/// A message type that contains itself lets the bytes, not the schema, set how
/// deep the decode goes, so the depth is bounded here.
fn decode_message_at(
    data: &[u8],
    message: &ProtobufMessageInfo,
    types: &Types<'_>,
    depth: usize,
) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let mut reader = WireReader::new(data);
    let mut result: Map<String, Value> = message
        .fields
        .iter()
        .map(|field| (field.name.clone(), default_value(field, types)))
        .collect();

    while !reader.is_empty() {
        let (number, wire_type) = reader.read_tag()?;
        let Some(field) = message.fields.iter().find(|field| field.id == number) else {
            reader.skip_field(wire_type)?;
            continue;
        };
        let value = field_value(&mut reader, wire_type, field, types, depth)?;
        if field.rule.as_deref() != Some("repeated") {
            result.insert(field.name.clone(), value);
        } else if let Some(Value::Array(items)) = result.get_mut(&field.name) {
            items.push(value);
        }
    }

    Ok(Value::Object(result))
}

fn field_value(
    reader: &mut WireReader<'_>,
    wire_type: u32,
    field: &ProtobufFieldInfo,
    types: &Types<'_>,
    depth: usize,
) -> Result<Value, String> {
    let type_name = field.resolved_type_name.as_deref();
    match field.resolved_kind.as_str() {
        "message" => {
            let data = reader.read_bytes()?;
            match types.message(type_name) {
                Some(message) => decode_message_at(data, message, types, depth + 1),
                None => Ok(Value::Object(Map::new())),
            }
        }
        // The value's name, or its number if no name has it.
        "enum" => {
            let number = low_u32(reader.read_varint()?).cast_signed();
            let name = types
                .enums(type_name)
                .flat_map(|e| &e.values)
                .find(|(_, value)| **value == number);
            Ok(name.map_or_else(|| number.into(), |(name, _)| name.clone().into()))
        }
        _ => scalar_value(reader, wire_type, &field.field_type),
    }
}

/// A scalar is read as its type says, whatever its tag's wire type is.
fn scalar_value(
    reader: &mut WireReader<'_>,
    wire_type: u32,
    type_name: &str,
) -> Result<Value, String> {
    let value: Value = match type_name {
        "string" => String::from_utf8(reader.read_bytes()?.to_vec())
            .map_err(|_| "Invalid UTF-8 in string field")?
            .into(),
        "bytes" => base64_encode(reader.read_bytes()?).into(),
        "bool" => (reader.read_varint()? != 0).into(),
        "int32" => low_u32(reader.read_varint()?).cast_signed().into(),
        "int64" => reader.read_varint()?.cast_signed().to_string().into(),
        "uint32" => low_u32(reader.read_varint()?).into(),
        "uint64" => reader.read_varint()?.to_string().into(),
        "sint32" => decode_zigzag32(low_u32(reader.read_varint()?)).into(),
        "sint64" => decode_zigzag64(reader.read_varint()?).to_string().into(),
        "fixed32" => reader.read_fixed32()?.into(),
        "fixed64" => reader.read_fixed64()?.to_string().into(),
        "sfixed32" => reader.read_fixed32()?.cast_signed().into(),
        "sfixed64" => reader.read_fixed64()?.cast_signed().to_string().into(),
        "float" => float_value(f32::from_bits(reader.read_fixed32()?).into()),
        "double" => float_value(f64::from_bits(reader.read_fixed64()?)),
        _ => {
            reader.skip_field(wire_type)?;
            Value::Null
        }
    };
    Ok(value)
}

/// JSON has no infinity or NaN, so they become 0.
fn float_value(float: f64) -> Value {
    Number::from_f64(float).map_or_else(|| 0.into(), Value::Number)
}

fn default_value(field: &ProtobufFieldInfo, types: &Types<'_>) -> Value {
    if field.rule.as_deref() == Some("repeated") {
        return Value::Array(Vec::new());
    }
    match field.resolved_kind.as_str() {
        // The first name in alphabetical order.
        "enum" => types
            .enums(field.resolved_type_name.as_deref())
            .find_map(|e| e.values.keys().next())
            .cloned()
            .unwrap_or_default()
            .into(),
        "message" => Value::Null,
        _ => match field.field_type.as_str() {
            "string" | "bytes" => "".into(),
            "bool" => false.into(),
            "int64" | "uint64" | "sint64" | "fixed64" | "sfixed64" => "0".into(),
            _ => 0.into(),
        },
    }
}
