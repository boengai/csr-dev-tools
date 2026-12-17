//! SQL beautifying.

mod keywords;
mod tokenize;

use tokenize::{Token, tokenize};

/// The keyword runs that start a line, in the order they are tried.
const CLAUSES: &[&str] = &[
    "INSERT INTO",
    "DELETE FROM",
    "GROUP BY",
    "ORDER BY",
    "LEFT OUTER JOIN",
    "RIGHT OUTER JOIN",
    "FULL OUTER JOIN",
    "INNER JOIN",
    "LEFT JOIN",
    "RIGHT JOIN",
    "FULL JOIN",
    "CROSS JOIN",
    "NATURAL JOIN",
    "UNION ALL",
    "CREATE TABLE",
    "ALTER TABLE",
    "DROP TABLE",
    "SELECT",
    "FROM",
    "WHERE",
    "HAVING",
    "LIMIT",
    "OFFSET",
    "SET",
    "VALUES",
    "UNION",
    "EXCEPT",
    "INTERSECT",
    "JOIN",
    "ON",
    "AND",
    "OR",
    "RETURNING",
    "WITH",
    "UPDATE",
];

/// The clause `tokens` starts with, and how many keywords it spans.
fn match_clause(tokens: &[Token]) -> Option<(&'static str, usize)> {
    // Spares the walk down the list for every other token.
    let [Token::Keyword(_), ..] = tokens else {
        return None;
    };
    CLAUSES.iter().find_map(|&clause| {
        let mut ahead = tokens.iter();
        let words = clause.split(' ').try_fold(0, |count, word| {
            matches!(ahead.next(), Some(Token::Keyword(keyword)) if keyword == word)
                .then_some(count + 1)
        })?;
        Some((clause, words))
    })
}

struct Layout {
    out: String,
    indent: String,
    paren_depth: usize,
    is_first_clause: bool,
    /// The next token starts the line under a clause.
    after_clause: bool,
    /// In a select list, each comma ends a line.
    in_select: bool,
}

impl Layout {
    fn clause(&mut self, clause: &str) {
        if matches!(clause, "AND" | "OR") {
            self.start_line();
            self.out.push_str(&self.indent);
            self.in_select = false;
        } else {
            if !self.is_first_clause {
                self.start_line();
            }
            self.is_first_clause = false;
            self.in_select = clause == "SELECT";
        }
        self.out.push_str(clause);
        self.after_clause = true;
    }

    /// `token`, which follows a `--` comment if `after_comment`. Whether it is
    /// one: the line break that ends it stays, or the next token would end up
    /// inside it.
    fn token(&mut self, token: &Token, after_comment: bool) -> bool {
        match token {
            Token::OpenParen => {
                self.paren_depth += 1;
                if self.after_clause {
                    self.break_after_clause();
                } else if after_comment {
                    self.out.push_str(&self.indent);
                }
                self.out.push('(');
            }
            Token::CloseParen => {
                if after_comment {
                    self.out.push_str(&self.indent);
                }
                self.paren_depth = self.paren_depth.saturating_sub(1);
                self.out.push(')');
            }
            Token::Comma => {
                if after_comment {
                    self.out.push_str(&self.indent);
                }
                self.out.push(',');
                if self.paren_depth == 0 && self.in_select {
                    self.break_after_clause();
                } else {
                    self.out.push(' ');
                }
            }
            Token::Semicolon => {
                self.out.push(';');
                self.is_first_clause = true;
                self.after_clause = false;
                self.in_select = false;
            }
            Token::Dot => self.word(".", false, after_comment),
            Token::Keyword(text) | Token::Other(text) => self.word(text, true, after_comment),
            Token::LineComment(text) => {
                self.word(text, true, after_comment);
                self.out.push('\n');
                return true;
            }
        }
        false
    }

    fn word(&mut self, text: &str, spaced: bool, after_comment: bool) {
        if self.after_clause {
            self.break_after_clause();
        } else if after_comment {
            self.out.push_str(&self.indent);
        } else if spaced
            && self
                .out
                .chars()
                .last()
                .is_some_and(|last| !matches!(last, '\n' | ' ' | '(' | '.'))
        {
            self.out.push(' ');
        }
        self.out.push_str(text);
    }

    fn break_after_clause(&mut self) {
        self.new_line();
        self.after_clause = false;
    }

    fn new_line(&mut self) {
        self.out.push('\n');
        self.out.push_str(&self.indent);
    }

    /// Ends the line, unless a `--` comment has.
    fn start_line(&mut self) {
        if !self.out.ends_with('\n') {
            self.out.push('\n');
        }
    }
}

pub fn format(input: &str, _dialect: &str, indent: u32) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let tokens = tokenize(input);
    let mut layout = Layout {
        out: String::new(),
        indent: " ".repeat(indent as usize),
        paren_depth: 0,
        is_first_clause: true,
        after_clause: false,
        in_select: false,
    };
    let mut rest = tokens.as_slice();
    let mut after_comment = false;

    while let [token, tail @ ..] = rest {
        // Only the top level has clauses.
        let clause = (layout.paren_depth == 0).then(|| match_clause(rest));
        rest = if let Some((clause, words)) = clause.flatten() {
            layout.clause(clause);
            after_comment = false;
            &tail[words - 1..]
        } else {
            after_comment = layout.token(token, after_comment);
            tail
        };
    }

    layout.out.trim().to_string()
}
