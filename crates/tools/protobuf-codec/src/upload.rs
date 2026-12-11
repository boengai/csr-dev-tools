//! What an uploaded file is read as: `main`'s `read` of its direction profiles
//! and the text of bytes.

use crate::codec::Action;

/// What reading an uploaded file comes to: the state applies it, so that a
/// read that is no longer wanted touches nothing.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Upload {
    /// The format the source is read in; `None` keeps the one picked.
    pub(crate) format: Option<String>,
    /// A short success notice; `None` shows none.
    pub(crate) notice: Option<String>,
    pub(crate) source: String,
}

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// A file to decode that is named `.pb` or `.bin` is binary, as the Tool
/// downloads it, unless it starts with a byte-order mark: no protobuf message
/// does, so that is text.
fn is_binary_file(name: &str, bytes: &[u8]) -> bool {
    let name = name.to_ascii_lowercase();
    [".pb", ".bin"].iter().any(|ext| name.ends_with(ext)) && !bytes.starts_with(&BOM)
}

/// One character a byte, which keeps every byte value, as binary is held.
fn one_char_a_byte(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

/// `main`'s `read` of the direction profiles. An encode reads the file as
/// text. A decode of a `.pb` or `.bin` file reads it as Binary with no guess,
/// since bytes that happen to be hex digits are not hex text; any other file is
/// detected from its text.
pub(crate) fn read_upload(action: Action, name: &str, bytes: &[u8]) -> Upload {
    if action == Action::Encode {
        return Upload {
            format: None,
            notice: None,
            source: utf8_text(bytes),
        };
    }
    if is_binary_file(name, bytes) {
        return Upload {
            format: Some("binary".to_owned()),
            notice: Some(
                "Read as binary. Pick Hex or Base64 if the file holds that text.".to_owned(),
            ),
            source: one_char_a_byte(bytes),
        };
    }
    let text = utf8_text(bytes);
    let detected = logic_parsers::detect_protobuf_format(&text);
    Upload {
        notice: Some(format!("Auto-detected format: {detected}")),
        source: if detected == "binary" {
            one_char_a_byte(bytes)
        } else {
            text
        },
        format: Some(detected),
    }
}

/// What `TextDecoder` makes of bytes: UTF-8, a byte-order mark dropped, and
/// U+FFFD for what is not UTF-8.
pub(crate) fn utf8_text(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&BOM).unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}
