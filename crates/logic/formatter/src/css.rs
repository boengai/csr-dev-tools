//! CSS beautifying and minifying.

mod lookahead;

use crate::scan::{comment_len, copy, indent_unit, literal_len, push_indent, skip_whitespace};
use lookahead::{
    ends_with_selector_name, feature_parens, starts_url, statement_end, unquoted_url_end,
};

/// What is known about the statement since the last `{`, `}` or `;`.
#[derive(Default)]
struct Statement {
    /// It has a first character.
    started: bool,
    /// It is an at-rule.
    at_rule: bool,
    /// How deep in parentheses it is.
    parens: usize,
    /// The depth of an open `selector(` in the at-rule, or 0. Its colons are
    /// pseudo-class colons, not feature colons.
    selector_parens: usize,
    /// A declaration's first colon has been spaced; later ones are part of the
    /// value.
    colon_seen: bool,
    /// Where the statement that a colon read ahead into ends, and whether it is
    /// a selector (a `{` ends it).
    end: Option<(usize, bool)>,
}

struct Sheet<'a> {
    /// The whole input, which a colon reads ahead in.
    chars: &'a [char],
    out: String,
    unit: String,
    depth: usize,
    /// No space is added at the start of a line.
    at_line_start: bool,
    statement: Statement,
}

impl Sheet<'_> {
    /// A run of whitespace, before the character at `next`.
    fn space(&mut self, next: usize) {
        if self.at_line_start || self.out.is_empty() || self.out.ends_with(char::is_whitespace) {
            return;
        }
        let Some(&c) = self.chars.get(next) else {
            return;
        };
        // No space before `{`, `}`, `;` or a property's colon.
        let before_colon = c == ':' && self.spaced_colon(next);
        if !matches!(c, '{' | '}' | ';') && !before_colon {
            self.out.push(' ');
        }
    }

    /// Whether the colon at `at` is the one between a property and its value
    /// (or inside an at-rule's parenthesised condition), and not a pseudo-class
    /// or pseudo-element colon.
    fn spaced_colon(&mut self, at: usize) -> bool {
        if self.statement.at_rule {
            return feature_parens(self.statement.parens, self.statement.selector_parens) > 0;
        }
        if self.statement.colon_seen {
            return false;
        }
        let (end, is_selector) = match self.statement.end {
            Some(known @ (end, _)) if at < end => known,
            _ => {
                let end = statement_end(self.chars, at + 1);
                (end, self.chars.get(end) == Some(&'{'))
            }
        };
        self.statement.end = Some((end, is_selector));
        !is_selector
    }

    /// A character outside strings, comments and whitespace, which was at
    /// `at`. Whether the whitespace after it is to be skipped.
    fn code(&mut self, c: char, at: usize) -> bool {
        self.at_line_start = matches!(c, '{' | '}' | ';');
        if !self.statement.started {
            self.statement.started = true;
            self.statement.at_rule = c == '@';
        }
        match c {
            '{' => {
                self.trim_end();
                self.depth += 1;
                self.out.push_str(" {\n");
                self.indent();
                self.end_statement();
            }
            '}' => {
                self.trim_end();
                self.depth = self.depth.saturating_sub(1);
                self.out.push('\n');
                self.indent();
                self.out.push_str("}\n");
                self.indent();
                self.end_statement();
            }
            ';' => {
                self.out.push_str(";\n");
                self.indent();
                self.end_statement();
            }
            ':' => {
                if self.spaced_colon(at) {
                    self.out.push_str(": ");
                    self.statement.colon_seen = true;
                    return true;
                }
                self.out.push(':');
            }
            '(' => {
                self.statement.parens += 1;
                if self.statement.selector_parens == 0 && ends_with_selector_name(&self.out) {
                    self.statement.selector_parens = self.statement.parens;
                }
                self.out.push(c);
            }
            ')' => {
                self.statement.parens = self.statement.parens.saturating_sub(1);
                if self.statement.parens < self.statement.selector_parens {
                    self.statement.selector_parens = 0;
                }
                self.out.push(c);
            }
            _ => self.out.push(c),
        }
        false
    }

    /// A new statement starts. Whether the last was an at-rule stays until its
    /// first character says, and so does the cache of where it ended.
    fn end_statement(&mut self) {
        self.statement = Statement {
            at_rule: self.statement.at_rule,
            end: self.statement.end,
            ..Statement::default()
        };
    }

    fn trim_end(&mut self) {
        self.out.truncate(self.out.trim_end().len());
    }

    fn indent(&mut self) {
        push_indent(&mut self.out, &self.unit, self.depth);
    }
}

/// What follows the comment that a `/*` before `body` opened. A `/*` inside it
/// takes its `*` with it. A comment that never closes takes everything.
fn after_comment(mut body: &[char]) -> &[char] {
    loop {
        body = match body {
            ['*', '/', after @ ..] => return after,
            ['/', '*', after @ ..] | [_, after @ ..] => after,
            [] => return body,
        };
    }
}

pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let chars: Vec<char> = input.chars().collect();
    let mut sheet = Sheet {
        chars: &chars,
        out: String::with_capacity(input.len() * 2),
        unit: indent_unit(indent, use_tabs),
        depth: 0,
        at_line_start: true,
        statement: Statement::default(),
    };
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        let at = chars.len() - rest.len();
        rest = match (*first, tail) {
            ('/', ['*', body @ ..]) => after_comment(body),
            (quote @ ('"' | '\''), _) => {
                sheet.at_line_start = false;
                sheet.statement.started = true;
                sheet.out.push(quote);
                copy(&mut sheet.out, tail, literal_len(tail, quote))
            }
            (c, _) if c.is_whitespace() => {
                let after = skip_whitespace(tail);
                sheet.space(chars.len() - after.len());
                after
            }
            (c, _) => match starts_url(&chars, at)
                .then(|| unquoted_url_end(&chars, at))
                .flatten()
            {
                // An unquoted `url(...)` is one token: it can hold `:`, `;` and `//`.
                Some(end) => {
                    sheet.at_line_start = false;
                    sheet.statement.started = true;
                    sheet.out.extend(&chars[at..end]);
                    &chars[end..]
                }
                None if sheet.code(c, at) => skip_whitespace(tail),
                None => tail,
            },
        };
    }

    match sheet.out.trim_end() {
        "" => String::new(),
        trimmed => format!("{trimmed}\n"),
    }
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    // The last thing written is a `;` outside any string, which a `}` drops.
    let mut last_is_semicolon = false;
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            // A comment that never closes runs to the end.
            ('/', ['*', body @ ..]) => &body[comment_len(body).unwrap_or(body.len())..],
            (quote @ ('"' | '\''), _) => {
                out.push(quote);
                last_is_semicolon = false;
                copy(&mut out, tail, literal_len(tail, quote))
            }
            (c, _) if c.is_whitespace() => {
                let after = skip_whitespace(tail);
                let ends = out.chars().last().zip(after.first());
                if ends.is_some_and(|(last, &next)| !is_structural(last) && !is_structural(next)) {
                    out.push(' ');
                    last_is_semicolon = false;
                }
                after
            }
            ('}', _) => {
                if last_is_semicolon {
                    out.pop();
                }
                out.push('}');
                last_is_semicolon = false;
                tail
            }
            (';', _) => {
                out.push(';');
                last_is_semicolon = true;
                tail
            }
            // An escaped character is never structural.
            ('\\', [escaped, after @ ..]) => {
                out.extend(['\\', *escaped]);
                last_is_semicolon = false;
                after
            }
            (c, _) => {
                out.push(c);
                last_is_semicolon = false;
                tail
            }
        };
    }

    out
}

fn is_structural(c: char) -> bool {
    matches!(c, '{' | '}' | ':' | ';' | ',')
}
