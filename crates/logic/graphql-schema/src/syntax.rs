//! The syntax errors in a document, placed as `graphql-js` places them.
//!
//! `apollo-parser` reads an argument, an object field and a root operation
//! without the colon or the value after the name, and `apollo-compiler`'s AST
//! drops what is missing without an error, so `@deprecated(reason reason: "x")`
//! and `schema { query: }` parse. `graphql-js` refuses them. The syntax tree
//! still shows them, so the tree is read for them here.

use apollo_compiler::parser::SourceSpan;
use apollo_parser::cst::{
    Argument, CstNode, ObjectField, RootOperationTypeDefinition, SchemaDefinition, SchemaExtension,
};
use apollo_parser::{Parser, SyntaxNode};

/// A syntax error: where `graphql-js` would report it, and what it says.
pub(crate) struct Problem {
    pub(crate) message: String,
    pub(crate) offset: usize,
}

/// The first place a part is missing that `graphql-js` needs: the colon or the
/// value after the name of an argument, an object field or a root operation, and
/// the braces of a `schema`. It reports the token that follows, which is where
/// the missing part should have been. Braces with no root operation in them
/// are reported at the closing brace. Of all the parts missing it reports the
/// first in the text: a schema extension is the parent of the arguments before
/// its braces, so the tree's order is not the text's.
pub(crate) fn missing_part(sdl: &str) -> Option<Problem> {
    let tree = Parser::new(sdl).parse();
    tree.document()
        .syntax()
        .descendants()
        .filter_map(|node| {
            if let Some(open) = empty_braces(&node) {
                return Some(Problem {
                    message: "Expected a root operation type between the braces".to_owned(),
                    offset: next_token(sdl, open),
                });
            }
            let end: u32 = node.text_range().end().into();
            incomplete(&node).then(|| Problem {
                message: "Expected a colon and a value, or the braces of a schema".to_owned(),
                offset: next_token(sdl, end as usize),
            })
        })
        .min_by_key(|problem| problem.offset)
}

/// The end of the opening brace of a schema extension that has braces and no
/// root operation in them: `apollo-parser` drops the braces without an error,
/// and the directives before them are all that is left of the extension.
fn empty_braces(node: &SyntaxNode) -> Option<usize> {
    let extension = SchemaExtension::cast(node.clone())?;
    let open = extension.l_curly_token()?;
    let none = extension.root_operation_type_definitions().next().is_none();
    let end: u32 = open.text_range().end().into();
    none.then_some(end as usize)
}

/// Whether a node lacks one of its parts. Where `apollo-parser` reports the
/// error itself it has no node, so what is left is a node with a hole in it.
fn incomplete(node: &SyntaxNode) -> bool {
    let present = if let Some(argument) = Argument::cast(node.clone()) {
        [
            argument.name().is_some(),
            argument.colon_token().is_some(),
            argument.value().is_some(),
        ]
    } else if let Some(field) = ObjectField::cast(node.clone()) {
        [
            field.name().is_some(),
            field.colon_token().is_some(),
            field.value().is_some(),
        ]
    } else if let Some(root) = RootOperationTypeDefinition::cast(node.clone()) {
        [
            root.operation_type().is_some(),
            root.colon_token().is_some(),
            root.named_type().is_some(),
        ]
    } else {
        return SchemaDefinition::cast(node.clone())
            .is_some_and(|schema| schema.l_curly_token().is_none());
    };
    present.contains(&false)
}

/// Where `graphql-js` reports an error `apollo-parser` found at `span`.
///
/// - A string that never ends: for a block string, the end of the text; for a
///   one-line string, the end of its line. `apollo-parser` runs a one-line
///   string on to the end of the text.
/// - A description with no definition after it: `graphql-js` blames the
///   description when a name follows it, and the token after it otherwise.
/// - An `extend` with nothing to extend: the token after it.
pub(crate) fn placed(sdl: &str, span: SourceSpan, message: &str) -> usize {
    let (start, end) = (span.offset(), span.end_offset());
    let text = sdl.get(start..).unwrap_or_default();
    if message.contains("unterminated string") {
        if text.starts_with("\"\"\"") {
            return end;
        }
        return text
            .find(['\n', '\r'])
            .map_or(end, |line_end| start + line_end);
    }
    if message.contains("expected definition") && text.starts_with('"') {
        let next = next_token(sdl, end);
        let names_follow = sdl
            .get(next..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_');
        return if names_follow { start } else { next };
    }
    if message.contains("Invalid Type System Extension") {
        return next_token(sdl, start + "extend".len());
    }
    start
}

/// The offset of the next token at or after `from`: past white space, commas
/// and comments.
fn next_token(sdl: &str, from: usize) -> usize {
    let mut rest = sdl.get(from..).unwrap_or_default();
    let mut at = from;
    while let Some(character) = rest.chars().next() {
        let skipped = match character {
            ' ' | '\t' | '\n' | '\r' | ',' | '\u{feff}' => character.len_utf8(),
            '#' => rest.find(['\n', '\r']).unwrap_or(rest.len()),
            _ => break,
        };
        at += skipped;
        rest = rest.get(skipped..).unwrap_or_default();
    }
    at
}
