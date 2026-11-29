//! HTML beautifying, and the minifier in `html/minify.rs`.

mod minify;

use crate::scan::{indent_unit, push_indent, run_len};

pub use minify::minify;

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

fn is_void_element(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name.to_lowercase().as_str())
}

/// The name in what stands between `<` and `>`: `div` for `div class="a"`.
fn tag_name(inner: &str) -> &str {
    inner
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or("")
}

/// A line of the output, by what it does to the depth.
enum Line {
    /// An opening tag: what follows is inside it.
    Open(String),
    /// A closing tag.
    Close(String),
    /// A void or self-closing tag, a comment or text.
    Leaf(String),
}

/// How many of `tail`, which follows a `<`, run through the end of a comment.
fn comment_len(tail: &[char]) -> Option<usize> {
    let ['!', '-', '-', body @ ..] = tail else {
        return None;
    };
    body.windows(3)
        .position(|three| three == ['-', '-', '>'])
        .map(|at| at + 6)
}

/// How many of `tail`, which follows a `<`, run through the `>` that closes the
/// tag. A `>` inside quotes does not.
fn tag_len(tail: &[char]) -> Option<usize> {
    let mut quote = None;
    tail.iter()
        .position(|&c| {
            if let Some(open) = quote {
                if c == open {
                    quote = None;
                }
                return false;
            }
            if matches!(c, '"' | '\'') {
                quote = Some(c);
            }
            c == '>'
        })
        .map(|at| at + 1)
}

fn tag(text: String, inner: &[char]) -> Line {
    let inner: String = inner.iter().collect();
    let inner = inner.trim();
    if inner.starts_with('/') {
        Line::Close(text)
    } else if inner.ends_with('/') || is_void_element(tag_name(inner)) {
        Line::Leaf(text)
    } else {
        Line::Open(text)
    }
}

/// `<` and the first `len` of `tail`, and what follows them.
fn markup(tail: &[char], len: usize) -> (String, &[char]) {
    let (taken, rest) = tail.split_at(len);
    let mut text = String::from('<');
    text.extend(taken);
    (text, rest)
}

fn lines(input: &str) -> Vec<Line> {
    let chars: Vec<char> = input.chars().collect();
    let mut lines = Vec::new();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        rest = if *first != '<' {
            let (more, after) = tail.split_at(run_len(tail, |c| c != '<'));
            let mut text = String::from(*first);
            text.extend(more);
            let text = text.trim();
            if !text.is_empty() {
                lines.push(Line::Leaf(text.to_string()));
            }
            after
        } else if let Some(len) = comment_len(tail) {
            let (comment, after) = markup(tail, len);
            lines.push(Line::Leaf(comment));
            after
        } else if let Some(len) = tag_len(tail) {
            let (text, after) = markup(tail, len);
            lines.push(tag(text, &tail[..len - 1]));
            after
        } else {
            // Nothing closes this `<`, so it is text.
            lines.push(Line::Leaf("<".to_string()));
            tail
        };
    }

    lines
}

/// Blank input has no lines, so it gives an empty string.
pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    let unit = indent_unit(indent, use_tabs);
    let mut out = String::new();
    let mut depth: usize = 0;

    for line in lines(input) {
        let (text, opens) = match line {
            Line::Open(text) => (text, true),
            Line::Close(text) => {
                depth = depth.saturating_sub(1);
                (text, false)
            }
            Line::Leaf(text) => (text, false),
        };
        if !out.is_empty() {
            out.push('\n');
        }
        push_indent(&mut out, &unit, depth);
        out.push_str(&text);
        if opens {
            depth += 1;
        }
    }

    out
}
