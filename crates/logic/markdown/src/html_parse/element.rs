//! One element: the tag's name, its attributes and its children.

use super::{HtmlNode, Open, entities, split_text, text_node};

pub(super) enum Read {
    Node(HtmlNode),
    Open(Open),
}

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

fn skip_space(rest: &str) -> &str {
    rest.trim_start_matches([' ', '\t', '\n', '\r'])
}

/// Splits `rest` before the first character that `ends` a word.
fn split_word(rest: &str, ends: impl Fn(char) -> bool) -> (&str, &str) {
    let end = rest.find(ends).unwrap_or(rest.len());
    rest.split_at_checked(end).unwrap_or((rest, ""))
}

/// Reads what follows a `<`. Without a tag name there, it is text.
pub(super) fn parse(rest: &str) -> (Read, &str) {
    let (name, rest) = split_word(skip_space(rest), |c| {
        matches!(c, '>' | '/' | ' ' | '\t' | '\n' | '\r')
    });
    if name.is_empty() {
        return stray_bracket(rest);
    }
    let tag = name.to_lowercase();
    let (attrs, rest) = parse_attributes(rest);
    let (self_closing, rest) = match rest.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let rest = rest.strip_prefix('>').unwrap_or(rest);
    let read = if self_closing || VOID_ELEMENTS.contains(&tag.as_str()) {
        Read::Node(HtmlNode::Element {
            tag,
            attrs,
            children: Vec::new(),
        })
    } else {
        Read::Open(Open {
            tag,
            attrs,
            children: Vec::new(),
        })
    };
    (read, rest)
}

/// The `<` becomes text, with what follows it up to the next `<`. The
/// character where the name should be is lost.
fn stray_bracket(rest: &str) -> (Read, &str) {
    let mut tail = rest.chars();
    tail.next();
    let (text, after) = split_text(tail.as_str());
    (Read::Node(text_node(&format!("<{text}"))), after)
}

/// Reads attributes up to a `>` or a `/`.
fn parse_attributes(mut rest: &str) -> (Vec<(String, String)>, &str) {
    let mut attrs = Vec::new();
    // Every turn reads at least one byte, so there are no more turns than bytes.
    for _ in 0..rest.len() {
        rest = skip_space(rest);
        if rest.is_empty() || rest.starts_with(['>', '/']) {
            break;
        }
        // An `=` with no name before it.
        if let Some(after) = rest.strip_prefix('=') {
            rest = after;
            continue;
        }
        let (name, after) = split_word(rest, |c| matches!(c, '=' | '>' | '/' | ' ' | '\t' | '\n'));
        let after = skip_space(after);
        let (value, after) = match after.strip_prefix('=') {
            Some(value) => parse_value(skip_space(value)),
            None => ("", after),
        };
        attrs.push((name.to_lowercase(), entities::decode(value)));
        rest = after;
    }
    (attrs, rest)
}

/// A quoted value, or one that runs to a space, a `>` or a `/`.
fn parse_value(rest: &str) -> (&str, &str) {
    for quote in ['"', '\''] {
        if let Some(quoted) = rest.strip_prefix(quote) {
            return quoted.split_once(quote).unwrap_or((quoted, ""));
        }
    }
    split_word(rest, |c| matches!(c, ' ' | '\t' | '>' | '/' | '\n'))
}
