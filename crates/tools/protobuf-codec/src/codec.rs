//! What the Tool computes, with no page: the message types a schema defines,
//! the answer of `logic-parsers` for a direction, and the file a result is
//! downloaded as. `main`'s `DIRECTION_PROFILES` and the `computeFn` of its
//! schema.

use logic_parsers::{decode_protobuf, encode_protobuf, read_schema};
use serde::Deserialize;
use ui::text::trim_js;

/// What the dialog is open to do: `main`'s two dialogs, which are two profiles
/// of one component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Action {
    /// JSON to protobuf.
    #[default]
    Encode,
    /// Protobuf to JSON.
    Decode,
}

impl Action {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Encode => "Protobuf Encode",
            Self::Decode => "Protobuf Decode",
        }
    }

    pub(crate) fn fallback_error(self) -> &'static str {
        match self {
            Self::Encode => "Failed to encode protobuf",
            Self::Decode => "Failed to decode protobuf",
        }
    }

    pub(crate) fn upload_label(self) -> &'static str {
        match self {
            Self::Encode => "Upload JSON",
            Self::Decode => "Upload .pb",
        }
    }

    pub(crate) fn upload_name(self) -> &'static str {
        match self {
            Self::Encode => "upload-json",
            Self::Decode => "upload-pb",
        }
    }

    pub(crate) fn upload_accept(self) -> &'static str {
        match self {
            Self::Encode => ".json,application/json",
            Self::Decode => ".pb,.bin,.txt,.protobuf",
        }
    }

    pub(crate) fn source_placeholder(self) -> &'static str {
        match self {
            Self::Encode => r#"{"name": "Alice", "age": 30}"#,
            Self::Decode => "Paste encoded protobuf data...",
        }
    }

    pub(crate) fn result_placeholder(self) -> &'static str {
        match self {
            Self::Encode => {
                "Paste a .proto schema, pick a message type and enter JSON to encode it"
            }
            Self::Decode => {
                "Paste a .proto schema, pick a message type and paste encoded data to decode it"
            }
        }
    }

    pub(crate) fn download_label(self) -> &'static str {
        match self {
            Self::Encode => "Download encoded result",
            Self::Decode => "Download decoded JSON",
        }
    }
}

/// The formats an encoded message is written in, as `(value, label)`.
pub(crate) const FORMATS: [(&str, &str); 3] =
    [("base64", "Base64"), ("hex", "Hex"), ("binary", "Binary")];

/// What the schema defines: the names of its top-level messages, or why it is
/// not a schema. A blank schema is neither.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Types {
    pub(crate) error: Option<String>,
    pub(crate) names: Vec<String>,
}

/// `main`'s `parseProtobufSchema` for the message types: a schema that does
/// not parse has none, and says why.
pub(crate) fn read_types(schema: &str) -> Types {
    if trim_js(schema).is_empty() {
        return Types::default();
    }
    match read_schema(schema) {
        Ok(info) => Types {
            error: None,
            names: info.messages.into_iter().map(|m| m.name).collect(),
        },
        Err(error) => Types {
            error: Some(format!("Schema error: {}", error.message)),
            names: Vec::new(),
        },
    }
}

/// The message type in use: the one the visitor picked while the schema still
/// has it, else the first.
pub(crate) fn selected(names: &[String], chosen: &str) -> String {
    if names.iter().any(|name| name == chosen) {
        chosen.to_owned()
    } else {
        names.first().cloned().unwrap_or_default()
    }
}

/// What a direction is asked to do.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Input<'a> {
    pub(crate) schema: &'a str,
    pub(crate) message_type: &'a str,
    pub(crate) source: &'a str,
    pub(crate) format: &'a str,
}

impl Input<'_> {
    /// `main`'s `isEmpty`: with no schema, message type or source there is
    /// nothing to run, and no error. Binary bytes to decode may all be
    /// whitespace (`0x20`), so there only `""` is empty. When encoding, the
    /// format is the output's and the source is JSON, whatever it is.
    pub(crate) fn is_empty(&self, action: Action) -> bool {
        let source_is_bytes = action == Action::Decode && self.format == "binary";
        let no_source = if source_is_bytes {
            self.source.is_empty()
        } else {
            trim_js(self.source).is_empty()
        };
        trim_js(self.schema).is_empty() || self.message_type.is_empty() || no_source
    }
}

/// What the last run came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Nothing to run.
    #[default]
    Empty,
    Done(String),
    Failed(String),
}

/// The answer of `logic-parsers`: `{ output, success }` or `{ error, success }`.
#[derive(Deserialize)]
struct Answer {
    output: Option<String>,
    error: Option<String>,
    #[serde(default)]
    success: bool,
}

/// Runs the direction. A failure with no message says what the direction
/// could not do, as `main`'s `ToolStatus` does.
pub(crate) fn run(action: Action, input: Input<'_>) -> Outcome {
    if input.is_empty(action) {
        return Outcome::Empty;
    }
    let Input {
        schema,
        message_type,
        source,
        format,
    } = input;
    let text = match action {
        Action::Encode => encode_protobuf(schema, message_type, source, format),
        Action::Decode => decode_protobuf(schema, message_type, source, format),
    };
    match serde_json::from_str::<Answer>(&text) {
        Ok(answer) if answer.success => Outcome::Done(answer.output.unwrap_or_default()),
        Ok(answer) => Outcome::Failed(
            answer
                .error
                .filter(|message| !message.is_empty())
                .unwrap_or_else(|| action.fallback_error().to_owned()),
        ),
        Err(_) => Outcome::Failed(action.fallback_error().to_owned()),
    }
}

/// A file the browser is handed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Download {
    pub(crate) bytes: Vec<u8>,
    pub(crate) mime_type: &'static str,
    pub(crate) name: String,
}

/// The message type as a file name: each UTF-16 unit that is not a letter,
/// digit, `-` or `_` is an underscore, as `main`'s `replace(/[^a-zA-Z0-9-_]/g, '_')`.
fn safe_name(message_type: &str) -> String {
    message_type
        .encode_utf16()
        .map(|unit| match u8::try_from(unit).map(char::from) {
            Ok(c) if c.is_ascii_alphanumeric() || c == '-' || c == '_' => c,
            _ => '_',
        })
        .collect()
}

/// The result as `main`'s `download.build` makes it. Binary output is a string
/// of one character a byte, whose low eight bits are the byte.
pub(crate) fn download(
    action: Action,
    result: &str,
    message_type: &str,
    format: &str,
    stamp: i64,
) -> Download {
    let safe = safe_name(message_type);
    match action {
        Action::Encode if format == "binary" => Download {
            bytes: result
                .encode_utf16()
                .map(|unit| (unit & 0xff) as u8)
                .collect(),
            mime_type: "application/octet-stream",
            name: format!("encoded_{safe}_{stamp}.pb"),
        },
        Action::Encode => Download {
            bytes: result.as_bytes().to_vec(),
            mime_type: "text/plain",
            name: format!("encoded_{safe}_{stamp}.pb.txt"),
        },
        Action::Decode => Download {
            bytes: result.as_bytes().to_vec(),
            mime_type: "application/json",
            name: format!("decoded_{safe}_{stamp}.json"),
        },
    }
}
