//! Reads `.proto` source into a schema, and makes a sample JSON message from
//! one.

mod annotate;
mod browse;
mod lexer;
mod parser;
mod resolve;
mod sample;
mod types;

use crate::json;
pub use browse::{Detail, Entry, EntryKind, detail, entries, is_blank};
use types::ProtobufParseResult;
pub use types::{
    OneofInfo, ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo, ProtobufSchemaInfo,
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

/// The message a visitor picked by its short name, without its package or
/// parents. The page offers only top-level messages, so one of them wins over a
/// nested message of the same name; a nested name that no top-level message has
/// is the first one in declaration order.
pub(crate) fn message_by_name<'a>(
    messages: &'a [ProtobufMessageInfo],
    name: &str,
) -> Option<&'a ProtobufMessageInfo> {
    let named = |message: &&ProtobufMessageInfo| message.name == name;
    messages
        .iter()
        .find(named)
        .or_else(|| flat_messages(messages).into_iter().find(named))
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

/// Why `.proto` source is not a schema: the parser's message, and the line it
/// names, if it names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaError {
    pub message: String,
    pub line: Option<u32>,
}

impl std::fmt::Display for SchemaError {
    /// How the page words it: `Syntax error at line 3: ...`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "Syntax error at line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// `input` read as a schema.
pub fn read_schema(input: &str) -> Result<ProtobufSchemaInfo, SchemaError> {
    let source = input.trim();
    if source.is_empty() {
        return Err(SchemaError {
            message: "Empty input \u{2014} paste a .proto definition to parse".into(),
            line: None,
        });
    }
    parse(source).map_err(|message| SchemaError {
        line: line_number(&message),
        message,
    })
}

/// The parse result as JSON: `{ schema, success }`, or `{ error, line,
/// success }` for source that does not parse.
pub fn parse_protobuf_schema(input: &str) -> Result<String, String> {
    let result = match read_schema(input) {
        Ok(schema) => ProtobufParseResult::ok(schema),
        Err(error) => ProtobufParseResult::err(error.message, error.line),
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
/// as `parse_protobuf_schema` writes it. The name is a full name (`pkg.Outer.Item`,
/// as Protobuf to JSON lists nested messages) or a short one; a full name is
/// tried first, and a short one is read as `message_by_name` reads it.
pub fn generate_sample_json_from_schema(
    schema_json: &str,
    message_name: &str,
) -> Result<String, String> {
    let schema: ProtobufSchemaInfo =
        serde_json::from_str(schema_json).map_err(|e| e.to_string())?;
    let message = flat_messages(&schema.messages)
        .into_iter()
        .find(|message| message.full_name == message_name)
        .or_else(|| message_by_name(&schema.messages, message_name))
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
