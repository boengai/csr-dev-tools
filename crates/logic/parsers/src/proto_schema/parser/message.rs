//! Messages, their fields, and enums.

use std::collections::BTreeMap;

use super::Parser;
use crate::limits;
use crate::proto_schema::lexer::Token;
use crate::proto_schema::types::{
    OneofInfo, ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo,
};

impl Parser {
    pub(super) fn message(&mut self, namespace: &str) -> Result<ProtobufMessageInfo, String> {
        self.depth += 1;
        let message = self.message_body(namespace);
        self.depth -= 1;
        message
    }

    fn message_body(&mut self, namespace: &str) -> Result<ProtobufMessageInfo, String> {
        limits::check_depth(self.depth)?;
        self.expect(&Token::Message)?;
        let name = self.expect_ident()?;
        let full_name = format!("{namespace}.{name}");
        self.expect(&Token::LBrace)?;

        let mut message = ProtobufMessageInfo {
            fields: Vec::new(),
            full_name,
            name,
            nested_enums: Vec::new(),
            nested_messages: Vec::new(),
            oneofs: Vec::new(),
        };

        while *self.peek() != Token::RBrace {
            match self.peek() {
                Token::Message => message
                    .nested_messages
                    .push(self.message(&message.full_name)?),
                Token::Enum => message
                    .nested_enums
                    .push(self.enumeration(&message.full_name)?),
                Token::Oneof => {
                    let (oneof, fields) = self.oneof()?;
                    message.oneofs.push(oneof);
                    message.fields.extend(fields);
                }
                Token::Map => message.fields.push(self.map_field()?),
                Token::Repeated => message.fields.push(self.ruled_field("repeated")?),
                Token::Optional => message.fields.push(self.ruled_field("optional")?),
                Token::Required => message.fields.push(self.ruled_field("required")?),
                Token::Reserved | Token::Option => {
                    self.advance();
                    self.skip_statement()?;
                }
                Token::Ident(_) => message.fields.push(self.field(None)?),
                _ => return Err(self.unexpected(" in message")),
            }
        }

        self.expect(&Token::RBrace)?;
        Ok(message)
    }

    /// A field whose rule keyword is next.
    fn ruled_field(&mut self, rule: &str) -> Result<ProtobufFieldInfo, String> {
        self.advance();
        self.field(Some(rule.to_string()))
    }

    fn field(&mut self, rule: Option<String>) -> Result<ProtobufFieldInfo, String> {
        let field_type = self.type_name()?;
        self.field_tail(field_type, false, rule)
    }

    /// A map keeps only its value type.
    fn map_field(&mut self) -> Result<ProtobufFieldInfo, String> {
        self.expect(&Token::Map)?;
        self.expect(&Token::LAngle)?;
        self.type_name()?;
        self.expect(&Token::Comma)?;
        let value_type = self.type_name()?;
        self.expect(&Token::RAngle)?;
        self.field_tail(value_type, true, None)
    }

    /// `name = id [options];`, which every field ends with.
    fn field_tail(
        &mut self,
        field_type: String,
        is_map: bool,
        rule: Option<String>,
    ) -> Result<ProtobufFieldInfo, String> {
        let name = self.expect_ident()?;
        self.expect(&Token::Equals)?;
        let id = self.expect_u32()?;
        self.end_of_value()?;

        Ok(ProtobufFieldInfo {
            description: None,
            id,
            is_map,
            name: snake_to_camel(&name),
            // The kind is resolved once every type is known.
            resolved_kind: "scalar".to_string(),
            resolved_type_name: None,
            rule,
            field_type,
        })
    }

    /// Any `[options]`, then `;`.
    fn end_of_value(&mut self) -> Result<(), String> {
        if *self.peek() == Token::LBracket {
            self.advance();
            self.skip_block(
                &Token::LBracket,
                &Token::RBracket,
                "Unterminated field options",
            )?;
        }
        self.expect(&Token::Semicolon)
    }

    /// The oneof, and its fields, which belong to the message too.
    fn oneof(&mut self) -> Result<(OneofInfo, Vec<ProtobufFieldInfo>), String> {
        self.expect(&Token::Oneof)?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;

        let mut fields = Vec::new();
        while *self.peek() != Token::RBrace {
            if *self.peek() == Token::Option {
                self.advance();
                self.skip_statement()?;
                continue;
            }
            fields.push(self.field(None)?);
        }
        self.expect(&Token::RBrace)?;

        let oneof = OneofInfo {
            field_names: fields.iter().map(|field| field.name.clone()).collect(),
            name: snake_to_camel(&name),
        };
        Ok((oneof, fields))
    }

    pub(super) fn enumeration(&mut self, namespace: &str) -> Result<ProtobufEnumInfo, String> {
        self.expect(&Token::Enum)?;
        let name = self.expect_ident()?;
        let full_name = format!("{namespace}.{name}");
        self.expect(&Token::LBrace)?;

        let mut values = BTreeMap::new();
        while *self.peek() != Token::RBrace {
            match self.peek().clone() {
                Token::Option | Token::Reserved => {
                    self.advance();
                    self.skip_statement()?;
                }
                Token::Ident(value_name) => {
                    self.advance();
                    self.expect(&Token::Equals)?;
                    let number = self.expect_u32()?.cast_signed();
                    self.end_of_value()?;
                    values.insert(value_name, number);
                }
                _ => return Err(self.unexpected(" in enum")),
            }
        }
        self.expect(&Token::RBrace)?;

        Ok(ProtobufEnumInfo {
            full_name,
            name,
            values,
        })
    }

    fn type_name(&mut self) -> Result<String, String> {
        let leading = if *self.peek() == Token::Dot {
            self.advance();
            "."
        } else {
            ""
        };
        let first = format!("{leading}{}", self.expect_ident()?);
        self.dotted(first)
    }
}

/// Drops each `_` and capitalises the character after it.
fn snake_to_camel(name: &str) -> String {
    let mut result = String::with_capacity(name.len());
    let mut capitalize_next = false;
    for c in name.chars() {
        if c == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(c.to_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_snake_case_into_camel_case() {
        assert_eq!(snake_to_camel("user_name_2"), "userName2");
        assert_eq!(snake_to_camel("_x"), "X");
        assert_eq!(snake_to_camel("y_"), "y");
        assert_eq!(snake_to_camel("z__wV"), "zWV");
    }
}
