//! CSS beautifying and minifying.

use crate::scan::{comment_len, copy, indent_unit, literal_len, push_indent, skip_whitespace};

struct Sheet {
    out: String,
    unit: String,
    depth: usize,
    /// No space is added at the start of a line.
    at_line_start: bool,
}

impl Sheet {
    /// A run of whitespace, before `next`.
    fn space(&mut self, next: Option<&char>) {
        if !self.at_line_start && next.is_some_and(|c| !matches!(c, '{' | '}' | ';' | ':')) {
            self.out.push(' ');
        }
    }

    /// A character outside strings, comments and whitespace.
    fn code(&mut self, c: char) {
        self.at_line_start = matches!(c, '{' | '}' | ';');
        match c {
            '{' => {
                self.trim_end();
                self.depth += 1;
                self.out.push_str(" {\n");
                self.indent();
            }
            '}' => {
                self.trim_end();
                self.depth = self.depth.saturating_sub(1);
                self.out.push('\n');
                self.indent();
                self.out.push_str("}\n");
                self.indent();
            }
            ';' => {
                self.out.push_str(";\n");
                self.indent();
            }
            ':' => self.out.push_str(": "),
            _ => self.out.push(c),
        }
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

    let mut sheet = Sheet {
        out: String::with_capacity(input.len() * 2),
        unit: indent_unit(indent, use_tabs),
        depth: 0,
        at_line_start: true,
    };
    let chars: Vec<char> = input.chars().collect();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            ('/', ['*', body @ ..]) => after_comment(body),
            (quote @ ('"' | '\''), _) => {
                sheet.at_line_start = false;
                sheet.out.push(quote);
                copy(&mut sheet.out, tail, literal_len(tail, quote))
            }
            (c, _) if c.is_whitespace() => {
                let after = skip_whitespace(tail);
                sheet.space(after.first());
                after
            }
            (c, _) => {
                sheet.code(c);
                tail
            }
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
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            ('/', ['*', body @ ..]) => {
                // The last character of a comment that never closes is kept.
                &body[comment_len(body).unwrap_or(body.len().saturating_sub(1))..]
            }
            (quote @ ('"' | '\''), _) => {
                out.push(quote);
                copy(&mut out, tail, literal_len(tail, quote))
            }
            (c, _) if c.is_whitespace() => {
                let after = skip_whitespace(tail);
                if let (Some(last), Some(&next)) = (out.chars().last(), after.first())
                    && !is_structural(last)
                    && !is_structural(next)
                {
                    out.push(' ');
                }
                after
            }
            (c, _) => {
                out.push(c);
                tail
            }
        };
    }

    drop_last_semicolons(&out)
}

fn is_structural(c: char) -> bool {
    matches!(c, '{' | '}' | ':' | ';' | ',')
}

/// Drops each `;` that only whitespace separates from a `}`, in strings too.
fn drop_last_semicolons(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut chars = css.chars();
    while let Some(c) = chars.next() {
        if c != ';' || !chars.as_str().trim_start().starts_with('}') {
            out.push(c);
        }
    }
    out
}
