//! The marks that have a shape of their own. Each returns what it read and the
//! text after it.

use super::{Inline, Parsed, parse_chars};

/// A run of backticks, closed by the next run of the same length.
pub(super) fn code(rest: &[char]) -> Parsed<'_> {
    let ticks = rest.iter().take_while(|&&c| c == '`').count();
    let body = rest.get(ticks..)?;
    let mut at = 0;
    for run in body.chunk_by(|a, b| a == b) {
        let (content, from_run) = body.split_at_checked(at)?;
        if run.first() == Some(&'`') && run.len() == ticks {
            // One space on each side is not part of the code.
            let content = match content {
                [' ', inner @ .., ' '] => inner,
                _ => content,
            };
            let after = from_run.get(ticks..)?;
            return Some((Inline::Code(content.iter().collect()), after));
        }
        at += run.len();
    }
    None
}

/// The content between two copies of `mark`, at least one character long.
pub(super) fn delimited<'a>(rest: &'a [char], mark: &[char]) -> Option<(&'a [char], &'a [char])> {
    let body = rest.strip_prefix(mark)?;
    let close = body
        .get(1..)?
        .windows(mark.len())
        .position(|window| window == mark)?;
    let (content, closing) = body.split_at_checked(close + 1)?;
    Some((content, closing.get(mark.len()..)?))
}

/// Splits `rest` around the `close` that matches an `open` just before it,
/// and leaves that `close` out.
fn split_matching(rest: &[char], open: char, close: char) -> Option<(&[char], &[char])> {
    let mut depth = 0_usize;
    let at = rest.iter().position(|&c| {
        if c == open {
            depth += 1;
        } else if c == close {
            let Some(outer) = depth.checked_sub(1) else {
                return true;
            };
            depth = outer;
        }
        false
    })?;
    let (inside, closing) = rest.split_at_checked(at)?;
    Some((inside, closing.get(1..)?))
}

/// `[text](target)`, with brackets and parentheses balanced.
fn bracketed(rest: &[char]) -> Option<(&[char], String, &[char])> {
    let (text, after_text) = split_matching(rest.strip_prefix(&['['])?, '[', ']')?;
    let (target, after) = split_matching(after_text.strip_prefix(&['('])?, '(', ')')?;
    Some((text, target.iter().collect(), after))
}

pub(super) fn image(rest: &[char]) -> Parsed<'_> {
    let (alt, src, after) = bracketed(rest.strip_prefix(&['!'])?)?;
    let alt = alt.iter().collect();
    Some((Inline::Image { alt, src }, after))
}

pub(super) fn link(rest: &[char]) -> Parsed<'_> {
    let (text, url, after) = bracketed(rest)?;
    let text = parse_chars(text);
    Some((Inline::Link { text, url }, after))
}

/// `<url>`: no space or line end inside, and a `://` or an `@`.
pub(super) fn autolink(rest: &[char]) -> Parsed<'_> {
    let body = rest.strip_prefix(&['<'])?;
    let end = body.iter().position(|&c| matches!(c, '>' | ' ' | '\n'))?;
    let (content, closing) = body.split_at_checked(end)?;
    let after = closing.strip_prefix(&['>'])?;
    let url: String = content.iter().collect();
    if !url.contains("://") && !url.contains('@') {
        return None;
    }
    let text = parse_chars(content);
    Some((Inline::Link { text, url }, after))
}

/// A backslash, or two spaces or more, at the end of a line.
pub(super) fn line_break(rest: &[char]) -> Parsed<'_> {
    let after = match rest {
        ['\\', '\n', after @ ..] => after,
        [' ', ' ', tail @ ..] => {
            let end = tail.iter().position(|&c| c != ' ')?;
            tail.get(end..)?.strip_prefix(&['\n'])?
        }
        _ => return None,
    };
    Some((Inline::LineBreak, after))
}
