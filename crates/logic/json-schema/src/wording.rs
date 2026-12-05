//! What each keyword that fails says, in the words of `ajv`'s messages
//! ("must be string"). `jsonschema`'s own messages quote the data they were
//! given, which for a long value would fill the status slot, so these name the
//! schema's limit and never the instance.

use jsonschema::error::{TypeKind, ValidationErrorKind as Kind};
use serde_json::Value;

/// The most that is quoted of a name or a pattern the schema holds, in
/// characters.
const QUOTED: usize = 80;

/// `text` cut to [`QUOTED`] characters, with an ellipsis where it was.
fn quoted(text: &str) -> String {
    let mut shown: String = text.chars().take(QUOTED).collect();
    if shown.len() < text.len() {
        shown.push('…');
    }
    shown
}

/// A limit the schema holds, a number or a count, as `JSON.stringify` writes it.
fn limit(value: &Value) -> String {
    value.to_string()
}

/// `must NOT have fewer than N <unit>`, and the like.
fn count(bound: &str, number: u64, unit: &str) -> String {
    format!("must NOT have {bound} than {number} {unit}")
}

/// The message for a keyword that failed.
pub(crate) fn describe(kind: &Kind) -> String {
    match kind {
        Kind::AdditionalItems { limit } => count("more", *limit as u64, "items"),
        Kind::AdditionalProperties { .. } => "must NOT have additional properties".to_owned(),
        Kind::AnyOf { .. } => "must match a schema in anyOf".to_owned(),
        Kind::BacktrackLimitExceeded { .. } => {
            "pattern is too costly to match against this value".to_owned()
        }
        Kind::Constant { .. } => "must be equal to constant".to_owned(),
        Kind::Contains => "must contain at least 1 valid item".to_owned(),
        Kind::ContentEncoding { content_encoding } => {
            format!("must be encoded as {}", quoted(content_encoding))
        }
        Kind::ContentMediaType { content_media_type } => {
            format!("must be media type {}", quoted(content_media_type))
        }
        Kind::Custom { message, .. } => quoted(message),
        Kind::Enum { .. } => "must be equal to one of the allowed values".to_owned(),
        Kind::ExclusiveMaximum { limit: bound } => format!("must be < {}", limit(bound)),
        Kind::ExclusiveMinimum { limit: bound } => format!("must be > {}", limit(bound)),
        Kind::FalseSchema => "boolean schema is false".to_owned(),
        Kind::Format { format } => format!("must match format \"{}\"", quoted(format)),
        Kind::FromUtf8 { .. } => "must decode to UTF-8 text".to_owned(),
        Kind::MaxContains { limit } => format!("must contain no more than {limit} valid items"),
        Kind::MaxItems { limit } => count("more", *limit, "items"),
        Kind::Maximum { limit: bound } => format!("must be <= {}", limit(bound)),
        Kind::MaxLength { limit } => count("more", *limit, "characters"),
        Kind::MaxProperties { limit } => count("more", *limit, "properties"),
        Kind::MinContains { limit } => format!("must contain at least {limit} valid items"),
        Kind::MinItems { limit } => count("fewer", *limit, "items"),
        Kind::Minimum { limit: bound } => format!("must be >= {}", limit(bound)),
        Kind::MinLength { limit } => count("fewer", *limit, "characters"),
        Kind::MinProperties { limit } => count("fewer", *limit, "properties"),
        Kind::MultipleOf { multiple_of } => format!("must be multiple of {multiple_of}"),
        Kind::Not { .. } => "must NOT be valid".to_owned(),
        Kind::OneOfMultipleValid { .. } | Kind::OneOfNotValid { .. } => {
            "must match exactly one schema in oneOf".to_owned()
        }
        Kind::Pattern { pattern } => format!("must match pattern \"{}\"", quoted(pattern)),
        Kind::PropertyNames { .. } => "property name must be valid".to_owned(),
        Kind::Required { property } => format!(
            "must have required property '{}'",
            quoted(property.as_str().unwrap_or_default())
        ),
        Kind::Type { kind } => format!("must be {}", type_names(kind)),
        Kind::UnevaluatedItems { .. } => "must NOT have unevaluated items".to_owned(),
        Kind::UnevaluatedProperties { .. } => "must NOT have unevaluated properties".to_owned(),
        Kind::UniqueItems => "must NOT have duplicate items".to_owned(),
        Kind::Referencing(_) => "reference could not be resolved".to_owned(),
    }
}

/// The type or types a value must be, comma-joined as `ajv` joins them.
fn type_names(kind: &TypeKind) -> String {
    match kind {
        TypeKind::Single(only) => only.to_string(),
        TypeKind::Multiple(set) => set
            .into_iter()
            .map(|one| one.to_string())
            .collect::<Vec<_>>()
            .join(","),
    }
}
