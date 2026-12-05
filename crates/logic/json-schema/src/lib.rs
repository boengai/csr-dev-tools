//! JSON Schema Validator's check of JSON data against a schema, `main`'s
//! `src/utils/json-schema.ts` and the compute of `JsonSchemaValidator.tsx`,
//! with `jsonschema` in place of `ajv` (ADR-0033 §1).
//!
//! What stays as `main` has it: the data is read before the schema, a schema
//! with no `$schema` is draft-07, a document that is not JSON and a schema that
//! is not one are named in the same words, every violation is listed with the
//! path of the value that broke it, and data that conforms is written back as
//! `JSON.stringify(data, null, 2)` writes it. What changes is the wording of
//! the violations and what the engine reads (ADR-0033, Consequences); the
//! differences are in `tests/javascript.rs`.
//!
//! The input is untrusted. Nothing here fetches a `$ref`; the two documents,
//! the output, the depth of nesting, the violations and the work a pattern may
//! do are each bounded, and a bound that is met is a message, not a panic.

mod budget;
mod engine;
mod input;
mod measure;
mod number;
mod resolve;
mod scan;
mod stringify;
#[cfg(test)]
mod tests;
mod wording;

pub use budget::{MAX_LISTED_WORK, MAX_WORK};
pub use engine::MAX_VIOLATIONS;
pub use input::{MAX_DEPTH, MAX_INPUT_BYTES};
pub use stringify::MAX_OUTPUT_BYTES;

use engine::Found;
use input::{Document, read};
use stringify::stringify;

/// One keyword of the schema that the data breaks.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Violation {
    /// The JSON Pointer to the value that broke it, `/` for the document.
    pub path: String,
    /// The keyword that failed, `type` or `required`.
    pub keyword: String,
    pub message: String,
}

/// What a schema made of data that is JSON.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The data conforms, written as `JSON.stringify(data, null, 2)` writes it.
    Valid(String),
    /// The data breaks the schema: the first [`MAX_VIOLATIONS`] violations, and
    /// whether there were more.
    Invalid(Vec<Violation>, bool),
}

/// Checks `data` against `schema`, both JSON text. `Err` is why there is no
/// verdict: a document that is not JSON, a schema that is not one, or a bound
/// that was met.
pub fn validate(data: &str, schema: &str) -> Result<Outcome, String> {
    validate_within(data, schema, budget::LIMITS)
}

/// [`validate`] with the work cut where `limits` says, so that a test can
/// refuse a request that is small.
fn validate_within(data: &str, schema: &str, limits: budget::Limits) -> Result<Outcome, String> {
    let data = read(data, Document::Data)?;
    let schema = read(schema, Document::Schema)?;
    match engine::run(&schema, &data, budget::work_for(&schema, &data, limits)) {
        Found::TooMuch => Err(
            "This schema and data ask for more checking than this page does: shorten the data, or the schema's $refs"
                .to_owned(),
        ),
        Found::NotASchema => Err("Invalid JSON Schema".to_owned()),
        Found::Violations(found, more) if !found.is_empty() => Ok(Outcome::Invalid(found, more)),
        Found::Violations(..) => stringify(&data).map(Outcome::Valid).ok_or_else(|| {
            format!(
                "The validated JSON is over {} MiB once indented",
                MAX_OUTPUT_BYTES >> 20
            )
        }),
    }
}

/// The Tool's compute: the data, indented, when it conforms; otherwise the
/// message for the status slot, `main`'s `describeErrors`.
pub fn check(data: &str, schema: &str) -> Result<String, String> {
    match validate(data, schema)? {
        Outcome::Valid(text) => Ok(text),
        Outcome::Invalid(found, more) => Err(list(&found, more)),
    }
}

/// The violations as lines under a count, `main`'s `describeErrors`.
fn list(found: &[Violation], more: bool) -> String {
    let count = found.len();
    let plural = if count == 1 && !more { "" } else { "s" };
    let plus = if more { "+" } else { "" };
    let mut text = format!("{count}{plus} validation error{plural}:");
    for violation in found {
        text.push('\n');
        text.push_str(&violation.path);
        text.push_str(" — ");
        text.push_str(&violation.message);
        text.push_str(" (keyword: ");
        text.push_str(&violation.keyword);
        text.push(')');
    }
    text
}
