//! The rules `graphql-js`'s `buildSchema` holds an SDL to (its
//! `specifiedSDLRules`), over `apollo-compiler`'s AST. `Schema::validate` is
//! stricter than `buildSchema` (it wants a `Query`, fields on every type and
//! interfaces implemented in full), so a schema `main` shows would be refused by
//! it; the AST is checked here instead, rule by rule.
//!
//! A schema that breaks one is [`Invalid`]. `graphql-js` words these as a plain
//! `Error`, which `main` shows as "Failed to parse GraphQL schema", so no rule
//! says which it was.
//!
//! The rules read the whole document, executable definitions included: those are
//! left out of the schema, but a directive, a type name or an object value in
//! one is still held to the rules.

use apollo_compiler::ast::Document;

mod known;
mod names;
mod usage;

/// A schema `buildSchema` refuses with a plain `Error`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Invalid;

/// `Ok` if the document breaks none of the rules.
pub(crate) fn validate(document: &Document) -> Result<(), Invalid> {
    names::check(document)?;
    usage::check(document, &known::Known::of(document))
}
