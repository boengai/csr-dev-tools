//! `box … end` blocks that hold messages: `box` only groups participants, so
//! such a block is meant as a `rect`.

use crate::text::{after_prefix, after_word, is_line_break, is_space, is_word, line_starts, trim};

/// What Mermaid's parser expects when it meets a message inside a `box`.
const EXPECTED: [&str; 4] = ["'end'", "'participant'", "'participant_actor'", "'destroy'"];

const DEFAULT_COLOR: &str = "rgb(200, 200, 200)";

/// Whether the parser's message is the one a message inside a `box` gives:
/// `Expecting`, then one of [`EXPECTED`], then `got`, on one line, and then
/// `'ACTOR'` after some space.
pub(crate) fn is_box_error(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    error.match_indices("got").any(|(got, _)| {
        let before = error.get(..got).unwrap_or_default();
        let after = error.get(got + "got".len()..).unwrap_or_default();
        let line = before.rsplit(is_line_break).next().unwrap_or_default();
        let named = line
            .split_once("expecting")
            .is_some_and(|(_, rest)| EXPECTED.iter().any(|name| rest.contains(name)));
        named
            && after.starts_with(is_space)
            && after.trim_start_matches(is_space).starts_with("'actor'")
    })
}

/// Whether an arrow follows some `box` line before the next word `end`.
pub(crate) fn box_holds_arrow(code: &str) -> bool {
    line_starts(code).any(|at| {
        let line = code
            .get(at..)
            .unwrap_or_default()
            .trim_start_matches(is_space);
        line.strip_prefix("box")
            .filter(|rest| !rest.starts_with(is_word))
            .and_then(|rest| rest.split_once('\n'))
            .is_some_and(|(_, body)| arrow_before_end(body))
    })
}

fn arrow_before_end(body: &str) -> bool {
    // `body` follows a line break, so no word runs into it.
    let mut previous = '\n';
    for (at, c) in body.char_indices() {
        let rest = body.get(at..).unwrap_or_default();
        if rest.starts_with("->") || rest.starts_with("-->") {
            return true;
        }
        let ends = !is_word(previous)
            && rest
                .strip_prefix("end")
                .is_some_and(|after| !after.starts_with(is_word));
        if ends {
            return false;
        }
        previous = c;
    }
    false
}

/// `code` with each `box` that holds a message turned into a `rect`.
pub(crate) fn to_rects(code: &str) -> String {
    let lines: Vec<&str> = code.split('\n').collect();
    let mut convert = vec![false; lines.len()];
    let mut open: Option<(usize, bool)> = None;
    for (index, line) in lines.iter().enumerate() {
        let line = trim(line);
        match open {
            None if after_word(line, "box").is_some() => open = Some((index, false)),
            Some((start, messages)) if after_word(line, "end").is_some() => {
                if let Some(slot) = convert.get_mut(start) {
                    *slot = messages;
                }
                open = None;
            }
            // `-->` and `->>` hold `->`.
            Some((start, _)) if line.contains("->") => open = Some((start, true)),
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
