//! JavaScript beautifying and minifying.

use crate::scan::{
    comment_len, copy, indent_unit, literal_len, push_indent, run_len, skip_whitespace,
};
use crate::syntax::{Slash, Syntax};
use crate::words::{is_bom, is_word, word_len};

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
    let mut stack = vec![Mode::Text];
    let mut rest = body;
    while let (Some(&mode), [c, tail @ ..]) = (stack.last(), rest) {
        rest = match (mode, *c, tail) {
            // An escaped character is never structural.
            (Mode::Text, '\\', [_, after @ ..]) => after,
            (Mode::Text, '`', _) => {
                stack.pop();
                tail
            }
            (Mode::Text, '$', ['{', after @ ..]) => {
                stack.push(Mode::Hole(1));
                after
            }
            (Mode::Hole(depth), '{', _) => {
                stack.pop();
                stack.push(Mode::Hole(depth + 1));
                tail
            }
            (Mode::Hole(depth), '}', _) => {
                stack.pop();
                if depth > 1 {
                    stack.push(Mode::Hole(depth - 1));
                }
                tail
            }
            (Mode::Hole(_), '`', _) => {
                stack.push(Mode::Text);
                tail
            }
            (Mode::Hole(_), quote @ ('\'' | '"'), _) => &tail[literal_len(tail, quote)..],
            (Mode::Hole(_), '/', ['/', ..]) => &rest[run_len(rest, is_not_line_terminator)..],
            (Mode::Hole(_), '/', ['*', after @ ..]) => {
                &after[comment_len(after).unwrap_or(after.len())..]
            }
            _ => tail,
        };
    }
    body.len() - rest.len()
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
    let mut syntax = Syntax::new();
    // How much follows the closing `/` of a regex that holds no tab. What lies
    // before it is read as text, as it always was, and is no token to `syntax`.
    let mut text_until: Option<usize> = None;

    while let [first, tail @ ..] = rest {
        let live = text_until.is_none_or(|end| rest.len() <= end);
        let after = match (*first, tail) {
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
                match c {
                    '\'' | '"' | '`' => {
                        out.push(c);
                        if live {
                            syntax.operand();
                        }
                        copy(&mut out, tail, string_or_template_len(tail, c))
                    }
                    '/' if live => {
                        out.push(c);
                        match syntax.slash(tail) {
                            // A regex that holds a tab is copied as written: a tab in it matters.
                            Slash::Tabbed(len) => copy(&mut out, tail, len),
                            Slash::Text(end) => {
                                text_until = Some(end);
                                tail
                            }
                            Slash::Plain => tail,
                        }
                    }
                    _ if live && is_word(c) => {
                        let start = out.len();
                        let after = copy(&mut out, rest, word_len(rest).max(1));
                        syntax.word(out.get(start..).unwrap_or_default());
                        after
                    }
                    // U+FEFF is whitespace to JavaScript and is copied, as it always was.
                    _ if live && !is_bom(c) => {
                        let len = syntax.punct(rest).max(1);
                        copy(&mut out, rest, len)
                    }
                    _ => {
                        out.push(c);
                        tail
                    }
                }
            }
        };
        // A line break ends a regex that was looked for in vain, wherever it is
        // read: in whitespace, a block comment, a string or a template.
        let (read, _) = rest.split_at(rest.len() - after.len());
        if read.iter().any(|&c| is_line_terminator(c)) {
            syntax.line_break();
        }
        rest = after;
    }

    out
}
