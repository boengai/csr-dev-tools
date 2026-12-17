//! The blocks marked out by a character on their lines: quotes and tables.

use super::{Block, parse_blocks_in, split_block};

pub(super) fn is_blockquote_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("> ") || trimmed == ">"
}

/// A line's text inside a quote. A line without a mark is a lazy continuation.
fn quoted_text(line: &str) -> &str {
    let trimmed = line.trim_start();
    match trimmed.strip_prefix("> ") {
        Some(text) => text,
        None if trimmed == ">" => "",
        None => trimmed,
    }
}

/// A quote runs to the next blank line, and its text is parsed as Markdown.
pub(super) fn parse_blockquote<'a>(lines: &'a [&'a str], depth: usize) -> (Block, &'a [&'a str]) {
    let (block, rest) = split_block(lines, |line| line.trim().is_empty());
    let inner: Vec<&str> = block.iter().map(|line| quoted_text(line)).collect();
    let children = parse_blocks_in(&inner.join("\n"), depth + 1);
    (Block::Blockquote { children }, rest)
}

pub(super) fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.contains('|')
        && trimmed.trim_matches('|').split('|').all(|cell| {
            let cell = cell.trim();
            cell.contains('-') && cell.chars().all(|c| matches!(c, '-' | ':' | ' '))
        })
}

fn cells(row: &str) -> Vec<String> {
    row.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// The header line, the separator, and every following line with a `|`.
pub(super) fn parse_table<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let headers = cells(lines.first().map_or("", |line| line.trim()));
    let body = lines.get(2..).unwrap_or_default();
    let rows: Vec<Vec<String>> = body
        .iter()
        .map(|line| line.trim())
        .take_while(|line| line.contains('|'))
        .map(cells)
        .collect();
    let rest = body.get(rows.len()..).unwrap_or_default();
    (Block::Table { headers, rows }, rest)
}
