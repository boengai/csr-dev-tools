//! Fenced and indented code blocks.

use super::Block;

pub(super) struct Fence {
    mark: char,
    length: usize,
    language: String,
}

pub(super) fn detect_fence(line: &str) -> Option<Fence> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let mark @ ('`' | '~') = trimmed.chars().next()? else {
        return None;
    };
    let info = trimmed.trim_start_matches(mark);
    let length = trimmed.len() - info.len();
    (length >= 3).then(|| Fence {
        mark,
        length,
        language: info.trim().to_string(),
    })
}

impl Fence {
    /// The same mark, at least as many times, and nothing after it.
    fn is_closed_by(&self, line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.len() >= self.length && trimmed.chars().all(|c| c == self.mark)
    }
}

/// A fence that is never closed takes every line that is left.
pub(super) fn parse_fenced<'a>(lines: &'a [&'a str], fence: &Fence) -> (Block, &'a [&'a str]) {
    let body = lines.get(1..).unwrap_or_default();
    let (code, rest) = match body.iter().position(|line| fence.is_closed_by(line)) {
        Some(close) => {
            let (code, closing) = body.split_at(close);
            (code, closing.get(1..).unwrap_or_default())
        }
        None => (body, Default::default()),
    };
    let block = Block::Code {
        language: fence.language.clone(),
        content: code.join("\n"),
    };
    (block, rest)
}

/// What a line adds to an indented code block: four spaces or a tab, or a
/// blank line.
pub(super) fn indented_line(line: &str) -> Option<&str> {
    line.strip_prefix("    ")
        .or_else(|| line.strip_prefix('\t'))
        .or_else(|| line.trim().is_empty().then_some(""))
}

pub(super) fn parse_indented<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let mut code: Vec<&str> = lines.iter().map_while(|line| indented_line(line)).collect();
    let rest = lines.get(code.len()..).unwrap_or_default();
    // Trailing blank lines are not part of the code.
    while code.last().is_some_and(|line| line.is_empty()) {
        code.pop();
    }
    let block = Block::Code {
        language: String::new(),
        content: code.join("\n"),
    };
    (block, rest)
}
