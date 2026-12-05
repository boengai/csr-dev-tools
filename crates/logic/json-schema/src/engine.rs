//! The schema compiled and the data run through it, bounded.

use jsonschema::error::ValidationErrorKind as Kind;
use jsonschema::{Draft, PatternOptions, ValidationError, Validator};
use serde_json::Value;

use crate::Violation;
use crate::budget::Work;
use crate::scan::mentions;
use crate::wording::describe;

/// The most violations that are collected. Data of many items can fail the
/// same keyword once per item, and a list of thousands is no more use to read.
pub const MAX_VIOLATIONS: usize = 100;

/// How many steps a pattern may take to match one value, for a pattern that
/// uses look-around or a back-reference (the others match in linear time). A
/// match past it is a violation of the pattern, never a hang.
const BACKTRACK_LIMIT: usize = 100_000;

/// The size of a compiled pattern, and of the cache its matcher grows, in
/// bytes. A pattern past it is a schema that cannot be compiled.
const PATTERN_BYTES: usize = 4 << 20;
const PATTERN_CACHE_BYTES: usize = 1_048_576;

/// The draft a schema is written for: draft-07 unless `$schema` names another
/// that is known, as `ajv` takes a schema with no `$schema`.
fn draft_of(schema: &Value) -> Option<Draft> {
    match Draft::Draft7.detect(schema) {
        Draft::Unknown => None,
        known => Some(known),
    }
}

/// The compiled schema, or `None` for one that is not a valid schema.
fn compile(schema: &Value) -> Option<Validator> {
    let draft = draft_of(schema)?;
    let patterns = PatternOptions::fancy_regex()
        .backtrack_limit(BACKTRACK_LIMIT)
        .size_limit(PATTERN_BYTES)
        .dfa_size_limit(PATTERN_CACHE_BYTES);
    jsonschema::options()
        .with_draft(draft)
        .with_pattern_options(patterns)
        // `ajv` reads `contentMediaType` and `contentEncoding` as notes, and the
        // draft-07 suite's optional tests expect them to be asserted: this
        // keeps `main`'s reading.
        .without_content_media_type_support("application/json")
        .without_content_encoding_support("base64")
        .offline()
        .build(schema)
        .ok()
}

/// What running the data through the schema found.
pub(crate) enum Found {
    /// The request is past what the page does.
    TooMuch,
    /// The schema is not one: a keyword with a value it cannot take, a `$ref`
    /// that does not resolve or loops, a pattern that does not compile.
    NotASchema,
    /// The violations, the first [`MAX_VIOLATIONS`] of them, and whether
    /// there were more.
    Violations(Vec<Violation>, bool),
}

/// The violations of `data` against `schema`, as much of them as `work` says.
pub(crate) fn run(schema: &Value, data: &Value, work: Work) -> Found {
    // Matched in full, so that a request past the work is refused before the
    // schema is compiled and no arm can be left out.
    match work {
        Work::Refuse => Found::TooMuch,
        Work::List => compile(schema).map_or(Found::NotASchema, |validator| list(&validator, data)),
        Work::First => compile(schema).map_or(Found::NotASchema, |validator| {
            first(&validator, schema, data)
        }),
    }
}

/// Every violation, up to [`MAX_VIOLATIONS`] and one more, which says there are
/// more.
fn list(validator: &Validator, data: &Value) -> Found {
    let mut found = Vec::new();
    for error in validator.iter_errors(data) {
        collect(&error, &mut found);
        if found.len() > MAX_VIOLATIONS {
            break;
        }
    }
    let more = found.len() > MAX_VIOLATIONS;
    found.truncate(MAX_VIOLATIONS);
    Found::Violations(found, more)
}

/// The first violation, which is built alone, and that there may be more. The
/// engine builds the error of an `anyOf` or `oneOf` with the errors of every
/// branch inside it, which for a request this large is more than there is
/// memory for: such a schema is only asked whether the data is valid.
fn first(validator: &Validator, schema: &Value, data: &Value) -> Found {
    if mentions(schema, &["anyOf", "oneOf"]) {
        let found = if validator.is_valid(data) {
            Vec::new()
        } else {
            vec![Violation {
                path: "/".to_owned(),
                keyword: "schema".to_owned(),
                message: "the data does not conform to the schema; this request is too large to say where"
                    .to_owned(),
            }]
        };
        let more = !found.is_empty();
        return Found::Violations(found, more);
    }
    let mut found = Vec::new();
    if let Err(error) = validator.validate(data) {
        collect(&error, &mut found);
        found.truncate(1);
    }
    let more = !found.is_empty();
    Found::Violations(found, more)
}

/// An error as `main` lists it: for `anyOf` and `oneOf` that no branch
/// satisfied, the errors of each branch come first, then the keyword's own, as
/// `ajv` writes them (`jsonschema` keeps the branches inside the error).
fn collect(error: &ValidationError<'_>, found: &mut Vec<Violation>) {
    if let Kind::AnyOf { context } | Kind::OneOfNotValid { context } = error.kind() {
        for inner in context.iter().flatten() {
            collect(inner, found);
        }
    }
    let path = error.instance_path().to_string();
    found.push(Violation {
        path: if path.is_empty() {
            "/".to_owned()
        } else {
            cut(&path)
        },
        keyword: error.kind().keyword().to_owned(),
        message: describe(error.kind()),
    });
}

/// The most characters of a path that are kept: a property name may be as long
/// as the document, and the message holds a path for each violation.
const MAX_PATH_CHARS: usize = 200;

fn cut(path: &str) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= MAX_PATH_CHARS {
        return path.to_owned();
    }
    // The end is kept too: sibling names often differ there.
    let half = MAX_PATH_CHARS / 2;
    let end = chars.len() - half;
    chars
        .iter()
        .take(half)
        .chain(['…'].iter())
        .chain(chars.iter().skip(end))
        .collect()
}
