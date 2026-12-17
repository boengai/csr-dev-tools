//! Ordered and unordered lists. Every item is one line: there is no nesting.

use super::{Block, ListItem};

/// The text of a `- `, `* ` or `+ ` item.
pub(super) fn unordered_item(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    ["- ", "* ", "+ "]
        .iter()
        .find_map(|mark| trimmed.strip_prefix(mark))
}

/// The number and the text of a `1. ` item.
pub(super) fn ordered_item(line: &str) -> Option<(&str, &str)> {
    let (number, text) = line.trim_start().split_once(". ")?;
    let digits = !number.is_empty() && number.chars().all(|c| c.is_ascii_digit());
    digits.then_some((number, text))
}

fn list_item(text: &str) -> ListItem {
    let boxes = [("[x] ", true), ("[X] ", true), ("[ ] ", false)];
    let task = boxes.iter().find_map(|&(mark, checked)| {
        text.strip_prefix(mark)
            .map(|content| (Some(checked), content))
    });
    let (checked, content) = task.unwrap_or((None, text));
    ListItem {
        checked,
        content: content.to_string(),
    }
}

pub(super) fn parse_unordered<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let items: Vec<ListItem> = lines
        .iter()
        .map_while(|line| unordered_item(line).map(list_item))
        .collect();
    let rest = lines.get(items.len()..).unwrap_or_default();
    (Block::UnorderedList { items }, rest)
}

/// The list starts at its first item's number, or at 1 if that does not fit
/// in a `u32`. The other numbers are ignored.
pub(super) fn parse_ordered<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let start = lines
        .first()
        .and_then(|line| ordered_item(line))
        .and_then(|(number, _)| number.parse().ok())
        .unwrap_or(1);
    let items: Vec<ListItem> = lines
        .iter()
        .map_while(|line| ordered_item(line).map(|(_, text)| list_item(text)))
        .collect();
    let rest = lines.get(items.len()..).unwrap_or_default();
    (Block::OrderedList { start, items }, rest)
}
