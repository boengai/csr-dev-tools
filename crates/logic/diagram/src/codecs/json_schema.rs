//! The JSON Schema codec (`src/diagram/codecs/json-schema.ts`): a schema as the
//! tables of its `definitions` or `$defs`.
//!
//! `main` reads whatever `JSON.parse` made of the text, and JavaScript's rules
//! decide what it does with a value of the wrong kind: a `required` that is a
//! string is a set of its letters, a `type` that is an array is looked up as the
//! text of the array, and a `required` that is a number throws. The same
//! functions are here, over [`serde_json::Value`], and what `main` throws is an
//! [`JsonSchemaError`] with the text V8 gives.

mod entries;
mod read;

use std::fmt;

use serde_json::Value;

use crate::codecs::ParseResult;
use crate::minters::IdMinters;

/// A `TypeError` that `main`'s parser throws, with V8's message, which
/// `importFromJsonSchema` shows after `Invalid JSON: `.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonSchemaError(String);

impl JsonSchemaError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn message(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for JsonSchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// `parseJsonSchema`: a table for each of the schema's `definitions` (or
/// `$defs`) that is an object, with a column for each of its properties that is
/// one, laid out in a grid; and a 1:N relation for each property with a `$ref`
/// to a definition. A definition that is not an object is an error and no table.
/// Of the ids, each table's columns are minted first and then the table, and the
/// relations last.
///
/// `Err` where `main` throws; the ids minted by then stay minted.
pub fn parse_json_schema(
    schema: &Value,
    minters: &mut dyn IdMinters,
) -> Result<ParseResult, JsonSchemaError> {
    read::parse(schema, minters)
}
