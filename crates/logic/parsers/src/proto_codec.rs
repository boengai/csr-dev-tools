//! Encodes JSON to the Protocol Buffers wire format and back, for a message
//! type from `.proto` source.

mod decode;
mod encode;
mod text;
mod wire;

use serde_json::Value;

use crate::json;
use crate::proto_schema::{self, ProtobufEnumInfo, ProtobufMessageInfo, ProtobufSchemaInfo};
pub use text::detect_protobuf_format;

/// `{ output, success: true }` or `{ error, success: false }`.
#[derive(serde::Serialize)]
struct CodecResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    success: bool,
}

fn envelope(result: Result<String, String>) -> String {
    let success = result.is_ok();
    let (output, error) = match result {
        Ok(output) => (Some(output), None),
        Err(error) => (None, Some(error)),
    };
    let result = CodecResult {
        output,
        error,
        success,
    };
    // Two strings and a boolean always serialise.
    serde_json::to_string(&result).unwrap_or_default()
}

/// `output_format` is `hex`, `base64` or `binary` (one character per byte).
/// Any other format gives an empty output. Returns the JSON of a
/// `{ output | error, success }` object.
pub fn encode_protobuf(
    schema_input: &str,
    message_type_name: &str,
    json_string: &str,
    output_format: &str,
) -> String {
    envelope(encode(
        schema_input,
        message_type_name,
        json_string,
        output_format,
    ))
}

/// As [`encode_protobuf`], from `input` in `input_format` to indented JSON.
pub fn decode_protobuf(
    schema_input: &str,
    message_type_name: &str,
    input: &str,
    input_format: &str,
) -> String {
    envelope(decode_input(
        schema_input,
        message_type_name,
        input,
        input_format,
    ))
}

fn schema(source: &str) -> Result<ProtobufSchemaInfo, String> {
    let source = source.trim();
    if source.is_empty() {
        return Err("Empty schema".into());
    }
    proto_schema::parse(source)
}

/// The types a message's fields can name.
struct Types<'a> {
    /// The top-level messages: the ones the page offers to pick from.
    top: &'a [ProtobufMessageInfo],
    messages: Vec<&'a ProtobufMessageInfo>,
    enums: Vec<&'a ProtobufEnumInfo>,
}

impl<'a> Types<'a> {
    fn of(schema: &'a ProtobufSchemaInfo) -> Self {
        Self {
            top: &schema.messages,
            messages: proto_schema::flat_messages(&schema.messages),
            enums: proto_schema::flat_enums(&schema.messages, &schema.enums),
        }
    }

    /// The message named `name`, without its package or parents. The page
    /// offers only top-level messages, so one of them wins over a nested
    /// message of the same name; a nested name that no top-level message has is
    /// the first one in declaration order.
    fn by_name(&self, name: &str) -> Result<&'a ProtobufMessageInfo, String> {
        let named = |message: &&ProtobufMessageInfo| message.name == name;
        self.top
            .iter()
            .find(named)
            .or_else(|| self.messages.iter().copied().find(named))
            .ok_or_else(|| format!("no such type: {name}"))
    }

    fn message(&self, full_name: Option<&str>) -> Option<&'a ProtobufMessageInfo> {
        self.messages
            .iter()
            .copied()
            .find(|message| Some(message.full_name.as_str()) == full_name)
    }

    /// Every enum with that full name, in order.
    fn enums<'s>(
        &'s self,
        full_name: Option<&'s str>,
    ) -> impl Iterator<Item = &'a ProtobufEnumInfo> + 's {
        self.enums
            .iter()
            .copied()
            .filter(move |e| Some(e.full_name.as_str()) == full_name)
    }
}

fn encode(
    schema_input: &str,
    message_type_name: &str,
    json_string: &str,
    output_format: &str,
) -> Result<String, String> {
    let schema = schema(schema_input)?;
    let types = Types::of(&schema);
    let message = types.by_name(message_type_name)?;
    let value: Value = serde_json::from_str(json_string).map_err(|e| e.to_string())?;
    let bytes = encode::encode_message(&value, message, &types)?;
    Ok(text::write_bytes(&bytes, output_format))
}

fn decode_input(
    schema_input: &str,
    message_type_name: &str,
    input: &str,
    input_format: &str,
) -> Result<String, String> {
    let schema = schema(schema_input)?;
    let types = Types::of(&schema);
    let message = types.by_name(message_type_name)?;
    let bytes = text::read_bytes(input, input_format)?;
    json::to_pretty(&decode::decode_message(&bytes, message, &types)?)
}
