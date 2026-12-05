//! The two documents, read as JSON, and what is refused before they are read.

use serde_json::Value;

/// The most that is read of the data or of the schema, in bytes: each is
/// checked alone. A schema compiles to a tree several times its size, and the
/// data is kept whole to be checked and written back, so past this the page
/// would go on working for no result the user could read.
pub const MAX_INPUT_BYTES: usize = 2 << 20;

/// How many levels of arrays and objects a document may nest: `serde_json`'s
/// own limit, which also bounds how deep the checking recurses.
pub const MAX_DEPTH: usize = 127;

/// Which of the two documents is read.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Document {
    Data,
    Schema,
}

impl Document {
    fn name(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Schema => "schema",
        }
    }
}

/// `JSON.parse` of `text`, or the message for why it is not read. `main`'s
/// messages for a document that is not JSON are kept; the two limits above are
/// this build's own.
pub(crate) fn read(text: &str, document: Document) -> Result<Value, String> {
    if text.len() > MAX_INPUT_BYTES {
        return Err(format!(
            "The JSON {} is over {} MiB, too large to validate here",
            document.name(),
            MAX_INPUT_BYTES >> 20
        ));
    }
    serde_json::from_str(text).map_err(|error| {
        if error.to_string().starts_with("recursion limit exceeded") {
            format!(
                "The JSON {} nests more than {MAX_DEPTH} levels deep",
                document.name()
            )
        } else {
            format!("Invalid JSON in {} input", document.name())
        }
    })
}
