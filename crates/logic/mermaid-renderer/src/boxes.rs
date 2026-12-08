//! `box … end` blocks that hold messages: `box` only groups participants, so
//! such a block is meant as a `rect`.

use crate::text::{after_prefix, after_word, is_line_break, is_space, is_word, trim};

/// What Mermaid's parser expects when it meets a message inside a `box`.
const EXPECTED: [&str; 4] = ["'end'", "'participant'", "'participant_actor'", "'destroy'"];

const DEFAULT_COLOR: &str = "rgb(200, 200, 200)";

/// Whether the parser's message is the one a message inside a `box` gives:
/// `Expecting`, then one of [`EXPECTED`], then `got`, on one line, and then
/// `'ACTOR'` after some space.
pub(crate) fn is_box_error(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    let mut start = 0;
    error.split_inclusive(is_line_break).any(|line| {
        let at = start;
        start += line.len();
        expected_end(line).is_some_and(|end| {
            let rest = line.get(end..).unwrap_or_default();
            rest.match_indices("got").any(|(got, said)| {
                error
                    .get(at + end + got + said.len()..)
                    .is_some_and(actor_follows)
            })
        })
    })
}

/// Where the first of [`EXPECTED`] after `Expecting` ends.
fn expected_end(line: &str) -> Option<usize> {
    let (_, rest) = line.split_once("expecting")?;
    let from = line.len() - rest.len();
    EXPECTED
        .iter()
        .filter_map(|name| rest.find(name).map(|at| from + at + name.len()))
        .min()
}

fn actor_follows(after: &str) -> bool {
    after.starts_with(is_space) && after.trim_start_matches(is_space).starts_with("'actor'")
}

/// A participant's declaration: what a `box` may hold, so an arrow written in
/// one, or in a comment, is not a message. `main` counts such an arrow, and so
/// takes a good `box` apart.
fn is_declaration(statement: &str) -> bool {
    ["participant", "actor", "create"]
        .iter()
        .any(|word| after_word(statement, word).is_some_and(|rest| rest.starts_with(is_space)))
}

/// Whether a message's arrow follows some `box` line before the next word
/// `end`. One pass: each `box`, arrow and `end` is met once.
pub(crate) fn box_holds_arrow(code: &str) -> bool {
    let mut previous = '\n';
    // Only space since the last line start, and since the last statement's.
    let mut leading = true;
    let mut fresh = true;
    let mut declaring = false;
    let mut commented = false;
    // A `box` was met, and its body starts after the next `\n`.
    let mut opened = false;
    let mut inside = false;
    for (at, c) in code.char_indices() {
        let rest = code.get(at..).unwrap_or_default();
        if fresh && !is_space(c) {
            declaring = is_declaration(rest);
            commented |= is_comment(rest);
        }
        if leading && !is_space(c) {
            opened |= rest
                .strip_prefix("box")
                .is_some_and(|after| !after.starts_with(is_word));
        }
        if inside && !declaring && !commented && rest.starts_with("->") {
            return true;
        }
        let ends = !is_word(previous)
            && rest
                .strip_prefix("end")
                .is_some_and(|after| !after.starts_with(is_word));
        inside &= !ends;
        if c == '\n' && opened {
            inside = true;
            opened = false;
        }
        if is_line_break(c) {
            leading = true;
            fresh = true;
            commented = false;
        } else {
            leading &= is_space(c);
            fresh = c == ';' || (fresh && is_space(c));
        }
        previous = c;
    }
    false
}

/// A line that is a comment from its start.
fn is_comment(line: &str) -> bool {
    line.starts_with("%%") || line.starts_with('#')
}

/// `code` with each `box` that holds a message turned into a `rect`: `main`'s
/// line by line rewrite, which here only ever converts less, where `main`'s
/// loses text. A header sharing its line (`;`) stays, and so does a box that
/// ends part way along a line. An arrow in a comment or in a participant's
/// declaration is no message.
pub(crate) fn to_rects(code: &str) -> String {
    let lines: Vec<&str> = code.split('\n').collect();
    let mut convert = vec![false; lines.len()];
    let mut open: Option<(usize, bool)> = None;
    for (index, line) in lines.iter().enumerate() {
        let line = trim(line);
        match open {
            None if after_word(line, "box").is_some() => {
                open = (!line.contains(';')).then_some((index, false));
            }
            Some((start, messages)) if after_word(line, "end").is_some() => {
                if let Some(slot) = convert.get_mut(start) {
                    *slot = messages;
                }
                open = None;
            }
            Some(_) if ends_part_way(line) => open = None,
            Some((start, _)) if holds_message(line) => open = Some((start, true)),
            _ => {}
        }
    }
    lines
        .iter()
        .zip(convert)
        .map(|(line, convert)| {
            let rect = convert.then(|| rect_line(line)).flatten();
            rect.unwrap_or_else(|| (*line).to_owned())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The statements of `line`, which a `;` divides, up to its comment.
fn statements(line: &str) -> impl Iterator<Item = &str> {
    line.split(';')
        .map(trim)
        .take_while(|statement| !is_comment(statement))
}

/// Whether an `end` follows a `;` on `line`.
fn ends_part_way(line: &str) -> bool {
    statements(line)
        .skip(1)
        .any(|statement| after_word(statement, "end").is_some())
}

/// Whether some statement of `line` is a message: not a declaration, and with
/// a sender before its arrow.
fn holds_message(line: &str) -> bool {
    statements(line).any(|statement| {
        // `-->` and `->>` hold `->`.
        !is_declaration(statement)
            && statement
                .split_once("->")
                .is_some_and(|(sender, _)| !sender.trim_end_matches('-').is_empty())
    })
}

fn rect_line(line: &str) -> Option<String> {
    let unindented = line.trim_start_matches(is_space);
    let indent = line.get(..line.len() - unindented.len())?;
    let tail = after_word(unindented, "box")?.trim_start_matches(is_space);
    let tail = tail.split(is_line_break).next().unwrap_or_default();
    let color = color_at(trim(tail)).unwrap_or(DEFAULT_COLOR);
    Some(format!("{indent}rect {color}"))
}

/// The `rgb()`, `rgba()`, hex or `transparent` colour `text` starts with.
fn color_at(text: &str) -> Option<&str> {
    let length = function_length(text, "rgb(")
        .or_else(|| function_length(text, "rgba("))
        .or_else(|| hex_length(text))
        .or_else(|| after_prefix(text, "transparent").map(|rest| text.len() - rest.len()))?;
    text.get(..length)
}

fn function_length(text: &str, open: &str) -> Option<usize> {
    let inside = after_prefix(text, open)?;
    let close = inside.find(')')?;
    (close > 0).then_some(open.len() + close + 1)
}

/// `#` and three to eight hex digits; further digits are left out.
fn hex_length(text: &str) -> Option<usize> {
    let digits = text
        .strip_prefix('#')?
        .bytes()
        .take(8)
        .take_while(u8::is_ascii_hexdigit)
        .count();
    (digits >= 3).then_some(digits + 1)
}
