//! GraphQL Schema Viewer's logic, `main`'s `src/utils/graphql-schema-viewer.ts`:
//! an SDL read into the types it defines, with their fields, arguments, values
//! and descriptions.
//!
//! `main` reads it with `graphql`'s `buildSchema`, and ADR-0033 §1 replaces
//! that with `apollo-compiler`. Its parser and AST read the text, but a schema
//! `main` shows must still show here, so the document is held to
//! `buildSchema`'s own rules instead of `Schema::validate`'s ([`rules`]).
//!
//! What differs from `main` is the wording of a syntax error, and the places
//! `graphql-js` accepts that `apollo-parser` does not: see the differential test
//! (`tests/javascript.rs`) for the list.

use std::cmp::Ordering;

use apollo_compiler::ast::Document;
use apollo_compiler::diagnostic::ToCliReport;
use apollo_compiler::validation::DiagnosticList;

mod build;
mod error;
mod model;
mod print;
mod rules;
mod standard;
mod syntax;

pub use error::ParseError;
pub use model::{ArgInfo, EnumValueInfo, FieldInfo, SchemaInfo, TypeInfo, TypeKind};

/// Reads `sdl`. The types are in the order `compare` gives their names, which
/// is `localeCompare`'s in the browser (ADR-0033 §3).
pub fn parse_schema(
    sdl: &str,
    compare: impl Fn(&str, &str) -> Ordering,
) -> Result<SchemaInfo, ParseError> {
    if is_blank(sdl) {
        return Err(ParseError::Empty);
    }
    let document = match Document::parse(sdl, "schema.graphql") {
        Ok(document) if syntax::missing_part(sdl).is_none() => document,
        Ok(_) => return Err(syntax_error(sdl, None)),
        Err(errors) => return Err(syntax_error(sdl, Some(&errors.errors))),
    };
    rules::validate(&document).map_err(|_| ParseError::Invalid)?;
    let mut schema = build::schema(&document, sdl)?;
    schema.types.sort_by(|a, b| compare(&a.name, &b.name));
    Ok(schema)
}

/// Whether `sdl` is nothing but what `String.prototype.trim` removes, which is
/// what `main` reads as no input: there is nothing to show, and no error.
pub fn is_blank(sdl: &str) -> bool {
    sdl.trim_matches(is_js_space).is_empty()
}

/// What `String.prototype.trim` removes: `WhiteSpace` and `LineTerminator`.
/// That holds U+FEFF, which Rust's `str::trim` keeps, and leaves out U+0085,
/// which it removes.
fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// The syntax error `graphql-js` meets first. `apollo-parser` lists the errors
/// of its lexer before those of its parser, and `graphql-js` stops at the first
/// it meets, so it is the one earliest in the text, as `graphql-js` places it.
fn syntax_error(sdl: &str, errors: Option<&DiagnosticList>) -> ParseError {
    let found = errors
        .into_iter()
        .flat_map(DiagnosticList::iter)
        .filter_map(|error| {
            let message = error.to_json().message;
            let offset = syntax::placed(sdl, error.error.location()?, &message);
            Some(syntax::Problem { message, offset })
        });
    let first = found
        .chain(syntax::missing_part(sdl))
        .min_by_key(|problem| problem.offset);
    match first {
        Some(problem) => ParseError::Located {
            line: error::line_of(sdl, problem.offset),
            message: problem.message,
        },
        None => ParseError::Invalid,
    }
}

#[cfg(test)]
mod tests;
