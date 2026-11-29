//! JavaScript beautifying and minifying.

use crate::scan::{comment_len, copy, indent_unit, literal_len, push_indent, run_len};

/// The whitespace the JavaScript formatter acts on; any other is copied.
fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn skip_blanks(chars: &[char]) -> &[char] {
    &chars[run_len(chars, is_blank)..]
}

fn is_not_newline(c: char) -> bool {
    c != '\n'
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
                copy(&mut out, tail, literal_len(tail, quote))
            }
            ('/', ['/', ..]) => {
                out.push('/');
                copy(&mut out, tail, run_len(tail, is_not_newline))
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

    let mut out = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = match (*first, tail) {
            // A template literal is not read as a string here.
            (quote @ ('\'' | '"'), _) => {
                out.push(quote);
                copy(&mut out, tail, literal_len(tail, quote))
            }
            ('/', ['/', body @ ..]) => &body[run_len(body, is_not_newline)..],
            ('/', ['*', body @ ..]) => &body[comment_len(body).unwrap_or(body.len())..],
            (c, _) => {
                out.push(if matches!(c, '\n' | '\r') { ' ' } else { c });
                tail
            }
        };
    }

    collapse_spaces(&out)
}

/// Makes one space of each run, inside strings too, and trims the result.
fn collapse_spaces(code: &str) -> String {
    let mut collapsed = String::with_capacity(code.len());
    for c in code.chars() {
        if c != ' ' || !collapsed.ends_with(' ') {
            collapsed.push(c);
        }
    }
    collapsed.trim().to_string()
}
