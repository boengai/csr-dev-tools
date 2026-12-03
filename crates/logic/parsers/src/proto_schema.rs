//! Reads `.proto` source into a schema, and makes a sample JSON message from
//! one.

mod lexer;
mod parser;
mod resolve;
mod sample;
mod types;

use crate::json;
use types::ProtobufParseResult;
pub(crate) use types::{
    ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo, ProtobufSchemaInfo,
};

pub(crate) fn parse(source: &str) -> Result<ProtobufSchemaInfo, String> {
    parser::parse(lexer::tokenize(source)?)
}

/// Each message followed by its nested ones.
pub(crate) fn flat_messages(messages: &[ProtobufMessageInfo]) -> Vec<&ProtobufMessageInfo> {
    messages
        .iter()
        .flat_map(|message| std::iter::once(message).chain(flat_messages(&message.nested_messages)))
        .collect()
}

/// `top_enums`, then each message's own followed by those of its nested
/// messages.
pub(crate) fn flat_enums<'a>(
    messages: &'a [ProtobufMessageInfo],
    top_enums: &'a [ProtobufEnumInfo],
) -> Vec<&'a ProtobufEnumInfo> {
    let nested = messages
        .iter()
        .flat_map(|message| flat_enums(&message.nested_messages, &message.nested_enums));
    top_enums.iter().chain(nested).collect()
}

/// The parse result as JSON: `{ schema, success }`, or `{ error, line,
/// success }` for source that does not parse. Source that stops partway
/// through a statement can still panic (kept from before the split).
pub fn parse_protobuf_schema(input: &str) -> Result<String, String> {
    let source = input.trim();
    let result = if source.is_empty() {
        ProtobufParseResult::err(
            "Empty input \u{2014} paste a .proto definition to parse".into(),
            None,
        )
    } else {
        match parse(source) {
            Ok(schema) => ProtobufParseResult::ok(schema),
            Err(error) => {
                let line = line_number(&error);
                ProtobufParseResult::err(error, line)
            }
        }
    };
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

/// The number after the first "line " in `error`.
fn line_number(error: &str) -> Option<u32> {
    let (_, after) = error.split_once("line ")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// A sample JSON message for the message named `message_name`, from a schema
/// as `parse_protobuf_schema` writes it.
pub fn generate_sample_json_from_schema(
    schema_json: &str,
    message_name: &str,
) -> Result<String, String> {
    let schema: ProtobufSchemaInfo =
        serde_json::from_str(schema_json).map_err(|e| e.to_string())?;
    let message = flat_messages(&schema.messages)
        .into_iter()
        .find(|message| message.name == message_name)
        .ok_or_else(|| format!("Message '{message_name}' not found"))?;
    json::to_pretty(&sample::generate_sample_json(
        message,
        &schema.messages,
        &schema.enums,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_line_number_of_an_error() {
        assert_eq!(line_number("at line 12: x line 3"), Some(12));
        assert_eq!(line_number("at line x"), None);
        assert_eq!(line_number("Unterminated field options"), None);
    }
}
