//! Why an SDL could not be read, in the words `main` shows.

use std::fmt;

use apollo_compiler::parser::SourceSpan;

/// What `parseGraphqlSchema` gives back instead of a schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The text is blank.
    Empty,
    /// A `GraphQLError` with a place: a syntax error, or a value a directive
    /// cannot take. `main` says "Syntax error at line N: …" for both.
    Located { line: usize, message: String },
    /// A schema the SDL rules refuse. `graphql-js` raises a plain `Error`
    /// for them, which `main` shows as one fixed message.
    Invalid,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("Input is empty"),
            Self::Located { line, message } => {
                write!(formatter, "Syntax error at line {line}: {message}")
            }
            Self::Invalid => formatter.write_str("Failed to parse GraphQL schema"),
        }
    }
}

impl ParseError {
    /// An error at `span` of `source`.
    pub(crate) fn at(source: &str, span: Option<SourceSpan>, message: &str) -> Self {
        Self::Located {
            line: span.map_or(1, |span| line_of(source, span.offset())),
            message: message.to_owned(),
        }
    }
}

/// The line the byte `offset` of `source` is on, 1 for the first. A line ends
/// at `\n`, `\r` or `\r\n`, as `graphql-js` counts them.
pub(crate) fn line_of(source: &str, offset: usize) -> usize {
    let bytes = source.as_bytes();
    let before = bytes.get(..offset).unwrap_or(bytes);
    let breaks = before
        .iter()
        .enumerate()
        .filter(|&(at, &byte)| {
            byte == b'\n' || (byte == b'\r' && before.get(at + 1) != Some(&b'\n'))
        })
        .count();
    breaks + 1
}
