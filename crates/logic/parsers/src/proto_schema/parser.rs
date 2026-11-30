//! Reads the tokens of a `.proto` file. Most statements it has no use for are
//! skipped.
//!
//! A statement that the tokens end in the middle of can read past
//! [`Token::Eof`], which panics, as it did before the split.

mod message;

use std::collections::VecDeque;

use super::lexer::Token;
use super::resolve::resolve_fields;
use super::types::ProtobufSchemaInfo;
use crate::bits::low_u32;

struct Parser {
    tokens: VecDeque<(Token, usize)>,
}

pub(super) fn parse(tokens: Vec<(Token, usize)>) -> Result<ProtobufSchemaInfo, String> {
    let mut schema = Parser {
        tokens: tokens.into(),
    }
    .schema()?;
    resolve_fields(&mut schema);
    Ok(schema)
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[0].0
    }

    /// The line of the next token.
    fn line(&self) -> usize {
        self.tokens[0].1
    }

    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        self.tokens.pop_front();
        token
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        if self.peek() == expected {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {expected:?}, found {:?} at line {}",
                self.peek(),
                self.line()
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.advance() {
            Token::Ident(name) => Ok(name),
            other => Err(format!(
                "Expected identifier, found {other:?} at line {}",
                self.line()
            )),
        }
    }

    /// An integer, cut to its low 32 bits.
    fn expect_u32(&mut self) -> Result<u32, String> {
        match self.advance() {
            Token::IntLit(number) => Ok(low_u32(number.cast_unsigned())),
            other => Err(format!(
                "Expected integer, found {other:?} at line {}",
                self.line()
            )),
        }
    }

    fn unexpected(&self, place: &str) -> String {
        format!(
            "Unexpected token {:?}{place} at line {}",
            self.peek(),
            self.line()
        )
    }

    fn schema(&mut self) -> Result<ProtobufSchemaInfo, String> {
        let mut schema = ProtobufSchemaInfo {
            enums: Vec::new(),
            messages: Vec::new(),
            package: None,
            syntax: None,
        };
        let mut namespace = String::new();

        while *self.peek() != Token::Eof {
            match self.peek() {
                Token::Syntax => {
                    self.advance();
                    self.expect(&Token::Equals)?;
                    if let Token::StringLit(syntax) = self.advance() {
                        schema.syntax = Some(syntax);
                    }
                    self.expect(&Token::Semicolon)?;
                }
                Token::Package => {
                    self.advance();
                    let first = self.expect_ident()?;
                    let package = self.dotted(first)?;
                    namespace = format!(".{package}");
                    schema.package = Some(package);
                    self.expect(&Token::Semicolon)?;
                }
                Token::Message => schema.messages.push(self.message(&namespace)?),
                Token::Enum => schema.enums.push(self.enumeration(&namespace)?),
                Token::Import => {
                    self.advance();
                    self.advance(); // the file name
                    self.expect(&Token::Semicolon)?;
                }
                Token::Option => {
                    self.advance();
                    self.skip_statement()?;
                }
                Token::Service => {
                    self.advance();
                    self.expect_ident()?;
                    self.expect(&Token::LBrace)?;
                    self.skip_block(&Token::LBrace, &Token::RBrace, "Unterminated service block")?;
                }
                _ => return Err(self.unexpected("")),
            }
        }
        Ok(schema)
    }

    /// `first`, followed by any `.name` parts.
    fn dotted(&mut self, first: String) -> Result<String, String> {
        let mut name = first;
        while *self.peek() == Token::Dot {
            self.advance();
            name.push('.');
            name.push_str(&self.expect_ident()?);
        }
        Ok(name)
    }

    /// Skips to the next `;`, past it.
    fn skip_statement(&mut self) -> Result<(), String> {
        while !matches!(self.peek(), Token::Semicolon | Token::Eof) {
            self.advance();
        }
        self.expect(&Token::Semicolon)
    }

    /// Skips past the `close` that ends a block whose `open` has been read.
    fn skip_block(
        &mut self,
        open: &Token,
        close: &Token,
        unterminated: &str,
    ) -> Result<(), String> {
        let mut depth = 1;
        while depth > 0 {
            match self.advance() {
                Token::Eof => return Err(unterminated.into()),
                token if token == *open => depth += 1,
                token if token == *close => depth -= 1,
                _ => {}
            }
        }
        Ok(())
    }
}
