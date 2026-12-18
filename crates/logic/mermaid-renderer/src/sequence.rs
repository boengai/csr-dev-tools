//! Where the statements of a sequence diagram are, read as Mermaid's own lexer
//! reads them (`sequenceDiagram.jison` of the pinned Mermaid): enough to find each
//! `box`, what it holds and the `end` that closes it. A source it cannot read
//! with certainty gives no statements, so nothing is rewritten from a guess.

use std::ops::Range;

use crate::text::{after_word, is_space, is_word, opens_line};

pub(crate) enum Kind {
    /// `box`, with the span of its header text (colour and title).
    Box(Range<usize>),
    /// A block that an `end` closes: `loop`, `rect`, `alt` and the others.
    Open,
    End,
    /// What a `box` may hold: `participant`, `actor` and `destroy`.
    Declare,
    /// Anything else: a message, a note, `create`, an `else`.
    Other,
}

pub(crate) struct Statement {
    pub(crate) kind: Kind,
    /// Where its first word starts.
    pub(crate) start: usize,
}

/// Blocks that an `end` closes, each with a line of text after it.
const BLOCKS: [&str; 8] = [
    "loop", "rect", "opt", "alt", "par", "par_over", "critical", "break",
];
/// Parts of a block that carry a line of text, and close nothing.
const SECTIONS: [&str; 3] = ["else", "and", "option"];
const DECLARES: [&str; 3] = ["participant", "actor", "destroy"];
/// Statements whose name is read as an identifier, like a declaration.
const NAMES: [&str; 2] = ["activate", "deactivate"];

/// The statements of `code`, from the line that declares the diagram; `None`
/// where something cannot be read: a `%{`, or a `@{` or a `{` that never closes.
pub(crate) fn scan(code: &str) -> Option<Vec<Statement>> {
    let masked = mask(code);
    let (at, word) = masked
        .match_indices("sequenceDiagram")
        .find(|(at, _)| masked.get(..*at).is_some_and(opens_line))?;
    let mut rest = masked.get(at + word.len()..)?;
    let mut found = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| is_space(c) || c == ';');
        let Some(first) = rest.chars().next() else {
            return Some(found);
        };
        let start = masked.len() - rest.len();
        let used = if first == '%' && rest.starts_with("%{") {
            return None;
        } else if is_comment(rest, first) {
            rest.find('\n').unwrap_or(rest.len())
        } else {
            let (kind, used) = statement(rest, start)?;
            found.push(Statement { kind, start });
            used
        };
        // A statement takes at least its first character.
        rest = rest.get(used.max(1)..)?;
    }
}

/// `source` as the lexer sees it, with every byte where it was: a `\r` is the
/// line break or the space that `\r\n` is cleaned to, and an entity (`#59;`) is
/// one word, so its `;` divides nothing.
fn mask(source: &str) -> String {
    let mut masked = String::with_capacity(source.len());
    // Where the entity that was just written ends.
    let mut skip = 0;
    for (at, c) in source.char_indices() {
        let rest = source.get(at..).unwrap_or_default();
        if at < skip {
            continue;
        }
        if let Some(width) = entity(rest) {
            masked.push_str(&"x".repeat(width));
            skip = at + width;
        } else if c == '\r' {
            masked.push(if rest.starts_with("\r\n") { ' ' } else { '\n' });
        } else {
            masked.push(c);
        }
    }
    masked
}

/// The length of the `#word;` that `text` starts with.
fn entity(text: &str) -> Option<usize> {
    let word = text.strip_prefix('#')?;
    let length = word.bytes().take_while(|b| is_word(char::from(*b))).count();
    (length > 0 && word.as_bytes().get(length) == Some(&b';')).then_some(length + 2)
}

/// A comment, as the lexer starts one: `#`, `%` and any character before `%%`.
fn is_comment(rest: &str, first: char) -> bool {
    first == '#'
        || first == '%'
        || (first != '}'
            && rest
                .get(first.len_utf8()..)
                .is_some_and(|after| after.starts_with("%%")))
}

/// The kind of the statement `rest` starts with, and how much of `rest` it takes.
fn statement(rest: &str, start: usize) -> Option<(Kind, usize)> {
    let taken = |after: &str| rest.len() - after.len();
    if let Some(after) = after_word(rest, "box") {
        let (from, to, end) = line(after);
        let words = taken(after);
        // An empty header is where the word ends, even after a comment.
        let text = if from == to {
            start + words..start + words
        } else {
            start + words + from..start + words + to
        };
        return Some((Kind::Box(text), words + end));
    }
    let word = |names: &[&'static str]| names.iter().find_map(|name| after_word(rest, name));
    if let Some(after) = word(&DECLARES) {
        return Some((Kind::Declare, taken(after) + declaration(after)?));
    }
    if let Some(after) = word(&NAMES) {
        return Some((Kind::Other, taken(after) + declaration(after)?));
    }
    if let Some(after) = word(&BLOCKS) {
        return Some((Kind::Open, taken(after) + line(after).2));
    }
    if let Some(after) = word(&SECTIONS) {
        return Some((Kind::Other, taken(after) + line(after).2));
    }
    if let Some(after) = after_word(rest, "end") {
        return Some((Kind::End, taken(after)));
    }
    if let Some(after) = after_word(rest, "create") {
        return Some((Kind::Other, taken(after)));
    }
    Some((Kind::Other, other(rest)?))
}

/// What a keyword's line holds: the text up to a `#`, a `;` or a line end, after
/// the space and the `#` comments before it. As offsets in `after`: where the
/// text starts and ends (trailing space left out), and where the lexer goes on.
fn line<'a>(after: &'a str) -> (usize, usize, usize) {
    let skip_space = |text: &'a str| text.trim_start_matches(|c| c != '\n' && is_space(c));
    let mut rest = skip_space(after);
    while rest.starts_with('#') {
        rest = skip_space(
            rest.get(rest.find('\n').unwrap_or(rest.len())..)
                .unwrap_or_default(),
        );
    }
    let from = after.len() - rest.len();
    let length = rest.find(['#', '\n', ';']).unwrap_or(rest.len());
    let text = rest
        .get(..length)
        .unwrap_or_default()
        .trim_end_matches(is_space);
    (from, from + text.len(), from + length)
}

/// How much of `after` a declaration takes: its name, its `@{…}` settings and
/// its `as` alias, up to the end of the statement.
fn declaration(after: &str) -> Option<usize> {
    let name = after.trim_start_matches(|c| c != '\n' && is_space(c));
    let lead = after.len() - name.len();
    if name.is_empty() || name.starts_with(['\n', ';', '#']) {
        return None;
    }
    let word = name
        .find(|c: char| is_space(c) || "<>:,;@".contains(c))
        .unwrap_or(name.len());
    let behind = name.get(word..).unwrap_or_default();
    let gap = behind.trim_start_matches(is_space);
    let named = lead + word;
    let (settings, alias) = match gap.strip_prefix("@{") {
        Some(inside) => {
            let close = inside.find('}')?;
            let closed = after.len() - inside.len() + close + 1;
            let tail = after.get(closed..).unwrap_or_default();
            (closed, tail.trim_start_matches(is_space))
        }
        None => (named, gap),
    };
    let spaced = after
        .get(settings..)
        .unwrap_or_default()
        .starts_with(is_space);
    match (spaced, after_word(alias, "as")) {
        (true, Some(text)) if text.starts_with(is_space) => {
            let between = after.get(settings..after.len() - alias.len())?;
            // Space that holds a line break ends the statement before `as`.
            if between.contains('\n') {
                return Some(settings);
            }
            Some(after.len() - text.len() + line(text).2)
        }
        _ if settings != named => Some(settings),
        _ => plain_name(name).map(|end| lead + end),
    }
}

/// Where a name that has no `@{` and no `as` ends: at a `;` or a line end, or
/// at the last `#` of a name that a `<`, `>`, `:`, `,` or `@` stops.
fn plain_name(name: &str) -> Option<usize> {
    let run = name
        .find(['<', '>', ':', '\n', ',', ';', '@'])
        .unwrap_or(name.len());
    match name.get(run..).and_then(|stop| stop.chars().next()) {
        None | Some('\n' | ';') => Some(run),
        Some(_) => name.get(..run)?.rfind('#'),
    }
}

/// How much of `rest` a statement takes that is neither a block nor a
/// declaration: up to a `;` or a line end, or a `#` once the text has begun.
fn other(rest: &str) -> Option<usize> {
    let accessible = after_word(rest, "accTitle").or_else(|| after_word(rest, "accDescr"));
    if let Some(after) = accessible {
        let after = after.trim_start_matches(is_space);
        if after.starts_with(':') {
            return Some(rest.find('\n').unwrap_or(rest.len()));
        }
        if let Some(text) = after.strip_prefix('{') {
            return Some(rest.len() - text.len() + text.find('}')? + 1);
        }
    }
    let statement = rest.get(..rest.find([';', '\n']).unwrap_or(rest.len()))?;
    let hash = statement
        .find(':')
        .and_then(|colon| Some(colon + statement.get(colon..)?.find('#')?));
    Some(hash.unwrap_or(statement.len()))
}
