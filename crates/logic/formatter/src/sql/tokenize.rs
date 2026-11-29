//! SQL tokens. Whitespace only separates them.

use super::keywords::SQL_KEYWORDS;
use crate::scan::{comment_len, run_len};

pub(super) enum Token {
    /// Uppercased.
    Keyword(String),
    Comma,
    OpenParen,
    CloseParen,
    Semicolon,
    Dot,
    /// Written out as it was read: an identifier, a literal, a number, an
    /// operator or a comment.
    Other(String),
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$')
}

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || c == '.'
}

/// How many of `body`, which follows a `'`, belong to its string. `''` is a
/// quote inside it. A string that never closes takes everything.
fn string_len(body: &[char]) -> usize {
    let mut rest = body;
    loop {
        rest = match rest {
            ['\'', '\'', after @ ..] => after,
            ['\'', after @ ..] => return body.len() - after.len(),
            [_, after @ ..] => after,
            [] => return body.len(),
        };
    }
}

/// How many of `tail` belong to the token that `first` starts.
fn token_len(first: char, tail: &[char]) -> usize {
    match (first, tail) {
        ('-', ['-', ..]) => run_len(tail, |c| c != '\n'),
        // The last character of a comment that never closes is left out, and
        // becomes a token of its own.
        ('/', ['*', body @ ..]) => 1 + comment_len(body).unwrap_or(body.len().saturating_sub(1)),
        ('\'', _) => string_len(tail),
        ('"' | '`', _) => tail
            .iter()
            .position(|&c| c == first)
            .map_or(tail.len(), |at| at + 1),
        ('<' | '>' | '!' | '=', ['=', ..]) | ('<', ['>', ..]) | ('|', ['|', ..]) => 1,
        ('.', [next, ..]) if next.is_ascii_digit() => run_len(tail, is_number),
        _ if first.is_ascii_digit() => run_len(tail, is_number),
        _ if is_word(first) => run_len(tail, is_word),
        _ => 0,
    }
}

fn token(text: String) -> Token {
    match text.as_str() {
        "," => Token::Comma,
        "(" => Token::OpenParen,
        ")" => Token::CloseParen,
        ";" => Token::Semicolon,
        "." => Token::Dot,
        _ => {
            let upper = text.to_uppercase();
            if SQL_KEYWORDS
                .split_ascii_whitespace()
                .any(|word| word == upper)
            {
                Token::Keyword(upper)
            } else {
                Token::Other(text)
            }
        }
    }
}

pub(super) fn tokenize(input: &str) -> Vec<Token> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = if first.is_whitespace() {
            tail
        } else {
            let (more, after) = tail.split_at(token_len(*first, tail));
            let mut text = String::from(*first);
            text.extend(more);
            tokens.push(token(text));
            after
        };
    }

    tokens
}
