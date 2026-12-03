//! The marks that have a shape of their own. Each returns what it read and the
//! text after it.

use super::{Inline, MAX_DEPTH, Parsed, Scan, parse_chars};

/// A run of backticks, closed by the next run of the same length.
pub(super) fn code<'a>(rest: &'a [char], scan: &Scan) -> Parsed<'a> {
    let ticks = scan.limit(rest.iter()).take_while(|&&c| c == '`').count();
    // A scan with nothing left to read has found no run.
    if ticks == 0 {
        return None;
    }
    let body = rest.get(ticks..)?;
    let (content, from_run) = body.split_at_checked(closing_run(body, ticks, scan)?)?;
    // One space on each side is not part of the code.
    let content = match content {
        [' ', inner @ .., ' '] => inner,
        _ => content,
    };
    Some((
        Inline::Code(content.iter().collect()),
        from_run.get(ticks..)?,
    ))
}

/// Where the first run of exactly `ticks` backticks in `body` starts.
fn closing_run(body: &[char], ticks: usize, scan: &Scan) -> Option<usize> {
    let mut run = 0;
    // A last char that is no backtick ends a run at the end of the text.
    let marks = body.iter().chain(&[' ']);
    for (at, &c) in scan.limit(marks).enumerate() {
        if c == '`' {
            run += 1;
        } else if run == ticks {
            return Some(at - run);
        } else {
            run = 0;
        }
    }
    None
}

/// The content between two copies of `mark`, at least one character long.
pub(super) fn delimited<'a>(
    rest: &'a [char],
    mark: &[char],
    scan: &Scan,
) -> Option<(&'a [char], &'a [char])> {
    let body = rest.strip_prefix(mark)?;
    let close = scan
        .limit(body.get(1..)?.windows(mark.len()))
        .position(|window| window == mark)?;
    let (content, closing) = body.split_at_checked(close + 1)?;
    Some((content, closing.get(mark.len()..)?))
}

/// Splits `rest` around the `close` that matches an `open` just before it,
/// and leaves that `close` out.
fn split_matching<'a>(
    rest: &'a [char],
    open: char,
    close: char,
    scan: &Scan,
) -> Option<(&'a [char], &'a [char])> {
    let mut depth = 0_usize;
    let at = scan.limit(rest.iter()).position(|&c| {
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
fn bracketed<'a>(rest: &'a [char], scan: &Scan) -> Option<(&'a [char], String, &'a [char])> {
    let (text, after_text) = split_matching(rest.strip_prefix(&['['])?, '[', ']', scan)?;
    let (target, after) = split_matching(after_text.strip_prefix(&['('])?, '(', ')', scan)?;
    Some((text, target.iter().collect(), after))
}

pub(super) fn image<'a>(rest: &'a [char], scan: &Scan) -> Parsed<'a> {
    let (alt, src, after) = bracketed(rest.strip_prefix(&['!'])?, scan)?;
    let alt = alt.iter().collect();
    Some((Inline::Image { alt, src }, after))
}

pub(super) fn link<'a>(rest: &'a [char], scan: &Scan, depth: usize) -> Parsed<'a> {
    if depth >= MAX_DEPTH {
        return None;
    }
    let (text, url, after) = bracketed(rest, scan)?;
    let text = parse_chars(text, scan, depth + 1);
    Some((Inline::Link { text, url }, after))
}

/// `<url>`: no space or line end inside, and a `://` or an `@`.
pub(super) fn autolink<'a>(rest: &'a [char], scan: &Scan, depth: usize) -> Parsed<'a> {
    if depth >= MAX_DEPTH {
        return None;
    }
    let body = rest.strip_prefix(&['<'])?;
    let end = scan
        .limit(body.iter())
        .position(|&c| matches!(c, '>' | ' ' | '\n'))?;
    let (content, closing) = body.split_at_checked(end)?;
    let after = closing.strip_prefix(&['>'])?;
    let url: String = content.iter().collect();
    if !url.contains("://") && !url.contains('@') {
        return None;
    }
    let text = parse_chars(content, scan, depth + 1);
    Some((Inline::Link { text, url }, after))
}

/// A backslash, or two spaces or more, at the end of a line.
pub(super) fn line_break<'a>(rest: &'a [char], scan: &Scan) -> Parsed<'a> {
    let after = match rest {
        ['\\', '\n', after @ ..] => after,
        [' ', ' ', tail @ ..] => {
            let end = scan.limit(tail.iter()).position(|&c| c != ' ')?;
            tail.get(end..)?.strip_prefix(&['\n'])?
        }
        _ => return None,
    };
    Some((Inline::LineBreak, after))
}
