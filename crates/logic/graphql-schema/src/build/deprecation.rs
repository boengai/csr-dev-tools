//! The directives `buildSchema` reads the value of while it builds, which can
//! fail there: `@deprecated(reason:)` and `@specifiedBy(url:)` take a string.

use apollo_compiler::Node;
use apollo_compiler::ast::{Argument, Directive, DirectiveList, Value};

use crate::error::ParseError;

/// What `@deprecated` without a reason says.
const DEFAULT_REASON: &str = "No longer supported";

fn directive<'a>(list: &'a DirectiveList, name: &str) -> Option<&'a Node<Directive>> {
    list.iter().find(|directive| directive.name == name)
}

fn argument<'a>(directive: &'a Directive, name: &str) -> Option<&'a Node<Argument>> {
    directive
        .arguments
        .iter()
        .find(|argument| argument.name == name)
}

/// `getDeprecationReason`: the reason of the first `@deprecated`, `None` for a
/// place without one. A reason that is not a string is an error where it is
/// written.
pub(super) fn reason(list: &DirectiveList, source: &str) -> Result<Option<String>, ParseError> {
    let Some(directive) = directive(list, "deprecated") else {
        return Ok(None);
    };
    match argument(directive, "reason") {
        None => Ok(Some(DEFAULT_REASON.to_owned())),
        Some(reason) => match &*reason.value {
            Value::String(text) => Ok(Some(text.clone())),
            _ => Err(ParseError::at(
                source,
                reason.value.location(),
                "Argument \"@deprecated(reason:)\" has invalid value: String cannot represent a non string value",
            )),
        },
    }
}

/// `getSpecifiedByURL`, which the viewer never shows: the `url` of the first
/// `@specifiedBy` must be a string.
pub(super) fn check_specified_by(list: &DirectiveList, source: &str) -> Result<(), ParseError> {
    let Some(directive) = directive(list, "specifiedBy") else {
        return Ok(());
    };
    match argument(directive, "url") {
        Some(url) if matches!(*url.value, Value::String(_)) => Ok(()),
        Some(url) => Err(ParseError::at(
            source,
            url.value.location(),
            "Argument \"@specifiedBy(url:)\" has invalid value: String cannot represent a non string value",
        )),
        None => Err(ParseError::at(
            source,
            directive.location(),
            "Argument \"@specifiedBy(url:)\" of required type \"String!\" was not provided.",
        )),
    }
}
