//! Splits `.proto` source into tokens. It reads bytes, so a character outside
//! ASCII is only text inside a string or a comment.

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Token {
    // Keywords
    Syntax,
    Package,
    Message,
    Enum,
    Oneof,
    Map,
    Repeated,
    Optional,
    Required,
    Reserved,
    Import,
    Option,
    Returns,
    Rpc,
    Service,
    Stream,
    // Symbols
    LBrace,    // {
    RBrace,    // }
    LBracket,  // [
    RBracket,  // ]
    LAngle,    // <
    RAngle,    // >
    LParen,    // (
    RParen,    // )
    Semicolon, // ;
    Equals,    // =
    Comma,     // ,
    Dot,       // .
    // Values
    Ident(String),
    IntLit(i64),
    StringLit(String),
    // Meta
    Eof,
}

/// Each token with its line, ending in [`Token::Eof`].
pub(super) fn tokenize(source: &str) -> Result<Vec<(Token, usize)>, String> {
    let mut lexer = Lexer {
        rest: source.as_bytes(),
        line: 1,
    };
    let mut tokens = Vec::new();
    loop {
        lexer.rest = skip_trivia(lexer.rest, &mut lexer.line);
        let line = lexer.line;
        let start = lexer.rest;
        let Some((&first, after)) = start.split_first() else {
            tokens.push((Token::Eof, line));
            return Ok(tokens);
        };
        // Every token takes its first byte here, so the loop always advances.
        lexer.rest = after;
        tokens.push((lexer.token(first, start)?, line));
    }
}

/// What follows the whitespace and comments at the start of `rest`, with their
/// newlines counted into `line`.
fn skip_trivia<'a>(mut rest: &'a [u8], line: &mut usize) -> &'a [u8] {
    loop {
        let (space, after) = split_while(rest, u8::is_ascii_whitespace);
        *line += newlines(space);
        if let Some(comment) = after.strip_prefix(b"//") {
            // The `//` is gone whatever the search finds, so the loop advances.
            let end = comment.iter().position(|byte| *byte == b'\n');
            rest = &comment[end.unwrap_or(comment.len())..];
        } else if let Some(body) = after.strip_prefix(b"/*") {
            // A comment that does not end leaves its last byte to be read.
            let (comment, end) = match body.windows(2).position(|pair| pair == b"*/") {
                Some(close) => (&body[..close], &body[close + 2..]),
                None => body.split_at(body.len().saturating_sub(1)),
            };
            *line += newlines(comment);
            rest = end;
        } else {
            return after;
        }
    }
}

fn split_while(bytes: &[u8], keep: impl Fn(&u8) -> bool) -> (&[u8], &[u8]) {
    let end = bytes
        .iter()
        .position(|byte| !keep(byte))
        .unwrap_or(bytes.len());
    bytes.split_at(end)
}

fn newlines(bytes: &[u8]) -> usize {
    bytes.split(|byte| *byte == b'\n').count() - 1
}

/// Both ends of every slice are next to an ASCII byte, so nothing is lost.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn punctuation(byte: u8) -> Option<Token> {
    Some(match byte {
        b'{' => Token::LBrace,
        b'}' => Token::RBrace,
        b'[' => Token::LBracket,
        b']' => Token::RBracket,
        b'<' => Token::LAngle,
        b'>' => Token::RAngle,
        b'(' => Token::LParen,
        b')' => Token::RParen,
        b';' => Token::Semicolon,
        b'=' => Token::Equals,
        b',' => Token::Comma,
        b'.' => Token::Dot,
        _ => return None,
    })
}

fn keyword_or_ident(word: &str) -> Token {
    match word {
        "syntax" => Token::Syntax,
        "package" => Token::Package,
        "message" => Token::Message,
        "enum" => Token::Enum,
        "oneof" => Token::Oneof,
        "map" => Token::Map,
        "repeated" => Token::Repeated,
        "optional" => Token::Optional,
        "required" => Token::Required,
        "reserved" => Token::Reserved,
        "import" => Token::Import,
        "option" => Token::Option,
        "returns" => Token::Returns,
        "rpc" => Token::Rpc,
        "service" => Token::Service,
        "stream" => Token::Stream,
        _ => Token::Ident(word.to_string()),
    }
}

struct Lexer<'a> {
    rest: &'a [u8],
    line: usize,
}

impl<'a> Lexer<'a> {
    /// The token that begins with `first`. `start` includes that byte, and
    /// `self.rest` follows it.
    fn token(&mut self, first: u8, start: &'a [u8]) -> Result<Token, String> {
        if let Some(token) = punctuation(first) {
            return Ok(token);
        }
        match first {
            b'"' | b'\'' => self.string(first),
            b'-' | b'0'..=b'9' => self.number(first, start),
            _ if first.is_ascii_alphabetic() || first == b'_' => Ok(self.ident(start)),
            _ => Err(format!(
                "Unexpected character '{}' at line {}",
                char::from(first),
                self.line
            )),
        }
    }

    /// A string's escapes are kept as they are written. Its newlines are not
    /// counted.
    fn string(&mut self, quote: u8) -> Result<Token, String> {
        let mut escaped = false;
        let close = self.rest.iter().position(|&byte| {
            let closes = !escaped && byte == quote;
            escaped = !escaped && byte == b'\\';
            closes
        });
        let Some(close) = close else {
            return Err(format!("Unterminated string at line {}", self.line));
        };
        let value = text(&self.rest[..close]);
        self.rest = &self.rest[close + 1..];
        Ok(Token::StringLit(value))
    }

    /// A decimal or `0x` integer, with an optional `-`.
    fn number(&mut self, first: u8, start: &'a [u8]) -> Result<Token, String> {
        let digits = if first == b'-' { self.rest } else { start };
        let after = match digits
            .strip_prefix(b"0x")
            .or_else(|| digits.strip_prefix(b"0X"))
        {
            Some(hex) => split_while(hex, u8::is_ascii_hexdigit).1,
            None => split_while(digits, u8::is_ascii_digit).1,
        };
        self.rest = after;
        let number = text(&start[..start.len() - after.len()]);

        // `-0X` is not taken as hexadecimal, so it does not parse.
        let value = if ["0x", "0X", "-0x"].iter().any(|p| number.starts_with(p)) {
            i64::from_str_radix(&number.replace("0x", "").replace("0X", ""), 16)
                .map_err(|e| format!("Invalid hex number at line {}: {e}", self.line))?
        } else {
            number
                .parse::<i64>()
                .map_err(|e| format!("Invalid number '{number}' at line {}: {e}", self.line))?
        };
        Ok(Token::IntLit(value))
    }

    fn ident(&mut self, start: &'a [u8]) -> Token {
        self.rest = split_while(self.rest, |b| b.is_ascii_alphanumeric() || *b == b'_').1;
        keyword_or_ident(&text(&start[..start.len() - self.rest.len()]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_and_tokens(source: &str) -> Vec<(Token, usize)> {
        tokenize(source).expect("tokens")
    }

    #[test]
    fn reads_every_symbol_and_keyword() {
        use Token as T;
        let tokens: Vec<Token> = lines_and_tokens(
            "{}[]<>();=,. syntax package message enum oneof map repeated optional \
             required reserved import option returns rpc service stream _a1 Syntax",
        )
        .into_iter()
        .map(|(token, _)| token)
        .collect();
        assert_eq!(
            tokens,
            [
                T::LBrace,
                T::RBrace,
                T::LBracket,
                T::RBracket,
                T::LAngle,
                T::RAngle,
                T::LParen,
                T::RParen,
                T::Semicolon,
                T::Equals,
                T::Comma,
                T::Dot,
                T::Syntax,
                T::Package,
                T::Message,
                T::Enum,
                T::Oneof,
                T::Map,
                T::Repeated,
                T::Optional,
                T::Required,
                T::Reserved,
                T::Import,
                T::Option,
                T::Returns,
                T::Rpc,
                T::Service,
                T::Stream,
                T::Ident("_a1".into()),
                T::Ident("Syntax".into()),
                T::Eof,
            ]
        );
    }

    #[test]
    fn counts_lines_through_whitespace_and_comments_but_not_strings() {
        assert_eq!(
            lines_and_tokens("a\n\n// b\n/* c\n\nd */ e \"f\ng\" h /**/\n"),
            [
                (Token::Ident("a".into()), 1),
                (Token::Ident("e".into()), 6),
                (Token::StringLit("f\ng".into()), 6),
                (Token::Ident("h".into()), 6),
                (Token::Eof, 7),
            ]
        );
    }

    #[test]
    fn a_comment_that_does_not_end_leaves_its_last_byte() {
        assert_eq!(
            lines_and_tokens("/* a\n\n}"),
            [(Token::RBrace, 3), (Token::Eof, 3)]
        );
        assert_eq!(lines_and_tokens("/*"), [(Token::Eof, 1)]);
        assert_eq!(lines_and_tokens("/*\n"), [(Token::Eof, 2)]);
        assert_eq!(
            tokenize("/*/"),
            Err("Unexpected character '/' at line 1".into())
        );
        // The last byte of "é" is read alone.
        assert_eq!(
            tokenize("/* é"),
            Err("Unexpected character '\u{a9}' at line 1".into())
        );
    }

    #[test]
    fn reads_strings_with_their_escapes() {
        assert_eq!(
            lines_and_tokens(r#""a\"b" 'é\\' "'""#),
            [
                (Token::StringLit(r#"a\"b"#.into()), 1),
                (Token::StringLit(r"é\\".into()), 1),
                (Token::StringLit("'".into()), 1),
                (Token::Eof, 1),
            ]
        );
        for open in ["\"", "'a", "\"a\\\"", "\"\\", "'\""] {
            assert_eq!(
                tokenize(open),
                Err("Unterminated string at line 1".into()),
                "{open}"
            );
        }
    }

    #[test]
    fn reads_decimal_and_hexadecimal_integers() {
        let numbers: Vec<Token> = lines_and_tokens("0 42 -7 0x1F 0X10 -0x2 007 12ab 0x1Fg")
            .into_iter()
            .map(|(token, _)| token)
            .collect();
        let int = Token::IntLit;
        assert_eq!(
            numbers,
            [
                int(0),
                int(42),
                int(-7),
                int(31),
                int(16),
                int(-2),
                int(7),
                int(12),
                Token::Ident("ab".into()),
                int(31),
                Token::Ident("g".into()),
                Token::Eof,
            ]
        );
    }

    #[test]
    fn refuses_a_number_that_does_not_parse() {
        let invalid = |source: &str| tokenize(source).expect_err(source);
        assert_eq!(
            invalid("\n-"),
            "Invalid number '-' at line 2: invalid digit found in string"
        );
        assert_eq!(
            invalid("-0X2"),
            "Invalid number '-0X2' at line 1: invalid digit found in string"
        );
        assert_eq!(
            invalid("0x"),
            "Invalid hex number at line 1: cannot parse integer from empty string"
        );
        assert_eq!(
            invalid("9223372036854775808"),
            "Invalid number '9223372036854775808' at line 1: number too large to fit in target type"
        );
    }

    #[test]
    fn refuses_a_character_it_does_not_know() {
        assert_eq!(
            tokenize("a\n@"),
            Err("Unexpected character '@' at line 2".into())
        );
        // A byte is shown as the character with its number.
        assert_eq!(
            tokenize("é"),
            Err("Unexpected character '\u{c3}' at line 1".into())
        );
    }
}
