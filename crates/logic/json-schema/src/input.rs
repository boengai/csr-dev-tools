//! The two documents, read as JSON, and what is refused before they are read.

use serde_json::{Number, Value};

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
    serde_json::from_str(text).map(as_doubles).map_err(|error| {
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

/// Every number as `JSON.parse` has it, a double. `serde_json` keeps an integer
/// that fits 64 bits as it is, so the check would compare `9007199254740993`
/// exactly and the data would be written back as `9007199254740992`: the text
/// the user copies would not pass the schema that passed it.
fn as_doubles(mut document: Value) -> Value {
    let mut pending = vec![&mut document];
    while let Some(value) = pending.pop() {
        match value {
            Value::Number(number) => {
                if let Some(double) = inexact(number) {
                    *number = double;
                }
            }
            Value::Array(items) => pending.extend(items.iter_mut()),
            Value::Object(members) => pending.extend(members.values_mut()),
            _ => {}
        }
    }
    document
}

/// The double that an integer is read as, when that is not the integer: one
/// past 2^53 that is not a whole number of doubles. The double is spelt in
/// full (`{:.0}`), not by its shortest digits, which would pass
/// `1000000000000000100` for `1000000000000000128`, the double it is.
fn inexact(number: &Number) -> Option<Number> {
    let whole = number
        .as_i64()
        .map(i128::from)
        .or_else(|| number.as_u64().map(i128::from))?;
    let double = number.as_f64()?;
    (format!("{double:.0}") != whole.to_string())
        .then(|| Number::from_f64(double))
        .flatten()
}
