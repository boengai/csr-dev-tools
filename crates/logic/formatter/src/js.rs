//! JavaScript beautifying and minifying.

use crate::scan::{
    comment_len, copy, indent_unit, literal_len, push_indent, run_len, skip_whitespace,
};

/// The whitespace the JavaScript formatter acts on; any other is copied.
fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn skip_blanks(chars: &[char]) -> &[char] {
    &chars[run_len(chars, is_blank)..]
}

fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn is_not_line_terminator(c: char) -> bool {
    !is_line_terminator(c)
}

/// Where one `${ ... }` hole of a template literal, or its text, is being read.
#[derive(Clone, Copy)]
enum Mode {
    Text,
    /// The brace depth.
    Hole(usize),
}

/// How many of `body`, which follows a backtick, belong to its template
/// literal, the closing backtick included. The `${ ... }` holes are read as
/// code, so a backtick, a quote, a comment or a brace in one does not end the
/// literal. It holds its own stack, so the nesting is bounded by memory, not by
/// the call stack. A literal that never closes takes everything.
fn template_len(body: &[char]) -> usize {
    let len = body.len();
    let mut stack = vec![Mode::Text];
    let mut i = 0;
    while i < len {
        let Some(&mode) = stack.last() else {
            break;
        };
        let c = body[i];
        let next = body.get(i + 1);
        match (mode, c) {
            (Mode::Text, '\\') => i += 2,
            (Mode::Text, '`') => {
                stack.pop();
                i += 1;
            }
            (Mode::Text, '$') if next == Some(&'{') => {
                stack.push(Mode::Hole(1));
                i += 2;
            }
            (Mode::Hole(depth), '{') => {
                stack.pop();
                stack.push(Mode::Hole(depth + 1));
                i += 1;
            }
            (Mode::Hole(depth), '}') => {
                stack.pop();
                if depth > 1 {
                    stack.push(Mode::Hole(depth - 1));
                }
                i += 1;
            }
            (Mode::Hole(_), '`') => {
                stack.push(Mode::Text);
                i += 1;
            }
            (Mode::Hole(_), quote @ ('\'' | '"')) => {
                let after = body.get(i + 1..).unwrap_or_default();
                i += 1 + literal_len(after, quote);
            }
            (Mode::Hole(_), '/') if next == Some(&'/') => {
                i += run_len(&body[i..], is_not_line_terminator);
            }
            (Mode::Hole(_), '/') if next == Some(&'*') => {
                let after = body.get(i + 2..).unwrap_or_default();
                i += 2 + comment_len(after).unwrap_or(after.len() + 2);
            }
            _ => i += 1,
        }
    }
    i.min(len)
}

/// How many of `body` belong to the literal that `quote` opened.
fn string_or_template_len(body: &[char], quote: char) -> usize {
    if quote == '`' {
        template_len(body)
    } else {
        literal_len(body, quote)
    }
}

pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let unit = indent_unit(indent, use_tabs);
    let mut out = String::new();
    let mut depth: usize = 0;
    let chars: Vec<char> = input.chars().collect();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            (quote @ ('\'' | '"' | '`'), _) => {
                out.push(quote);
                copy(&mut out, tail, string_or_template_len(tail, quote))
            }
            ('/', ['/', ..]) => {
                out.push('/');
                let after = copy(&mut out, tail, run_len(tail, is_not_line_terminator));
                // The comment ends at the line break; what follows starts a line.
                let after = skip_whitespace(after);
                if !after.is_empty() {
                    out.push('\n');
                    push_indent(&mut out, &unit, depth);
                }
                after
            }
            ('/', ['*', body @ ..]) => {
                out.push_str("/*");
                copy(&mut out, body, comment_len(body).unwrap_or(body.len()))
            }
            ('{', _) => {
                depth += 1;
                out.push_str(" {\n");
                push_indent(&mut out, &unit, depth);
                skip_blanks(tail)
            }
            ('}', _) => {
                depth = depth.saturating_sub(1);
                out.truncate(out.trim_end().len());
                out.push('\n');
                push_indent(&mut out, &unit, depth);
                out.push_str("}\n");
                // At the end of the input the last trim takes this off.
                push_indent(&mut out, &unit, depth);
                skip_blanks(tail)
            }
            (';', _) => {
                out.push(';');
                let after = skip_blanks(tail);
                // A `}` makes its own line. At the end the last trim applies.
                if after.first() != Some(&'}') {
                    out.push('\n');
                    push_indent(&mut out, &unit, depth);
                }
                after
            }
            (c, _) if is_blank(c) => {
                if !matches!(out.chars().last(), None | Some(' ' | '\n' | '\t')) {
                    out.push(' ');
                }
                skip_blanks(tail)
            }
            (c, _) => {
                out.push(c);
                tail
            }
        };
    }

    out.trim_end().to_string()
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(input.len());
    // Whitespace and comments between tokens make one space, written only when
    // something follows, so none at either end.
    let mut pending_space = false;
    let chars: Vec<char> = input.chars().collect();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            ('/', ['/', body @ ..]) => {
                pending_space = true;
                &body[run_len(body, is_not_line_terminator)..]
            }
            ('/', ['*', body @ ..]) => {
                pending_space = true;
                &body[comment_len(body).unwrap_or(body.len())..]
            }
            (c, _) if c.is_whitespace() => {
                pending_space = true;
                tail
            }
            (c, _) => {
                if pending_space && !out.is_empty() {
                    out.push(' ');
                }
                pending_space = false;
                out.push(c);
                match c {
                    '\'' | '"' | '`' => copy(&mut out, tail, string_or_template_len(tail, c)),
                    _ => tail,
                }
            }
        };
    }

    out
}
