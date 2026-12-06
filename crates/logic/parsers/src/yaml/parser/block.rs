//! Block maps and sequences, read by their indentation.
//!
//! Each function takes the lines and the position of the one it starts at, and
//! returns its value with the position after it. A line that no value takes is
//! an error, and the reader never drops it: see `misread.rs`.

use serde_json::{Map, Value};

use super::block_scalar;
use super::flow;
use super::lines::{Line, is_block_indicator};
use super::misread::over_indented;
use super::scalar::{self, key_text, split_key_value};
use crate::limits;

// `depth` is how many blocks enclose the one being read, and it is bounded.

/// A sequence, a map or a lone scalar at `start`. No lines at all are `null`.
pub(super) fn parse(
    lines: &[Line<'_>],
    start: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    limits::check_depth(depth)?;
    let Some(line) = lines.get(start) else {
        return Ok((Value::Null, start));
    };
    let content = line.content.trim_start();
    if is_item(content) {
        parse_sequence(lines, start, line.indent, depth)
    } else if split_key_value(content).is_some() {
        // A key read as the map reads it, so `"a: b"` is a scalar.
        parse_map(lines, start, line.indent, depth)
    } else {
        Ok((scalar::parse(content), start + 1))
    }
}

fn is_item(content: &str) -> bool {
    content == "-" || content.starts_with("- ")
}

/// The value written on the line at `pos` after a key at `key_indent`: a block
/// scalar (`|`, `>`, which takes the deeper lines after it), a flow collection
/// or a plain scalar. Returns it and the line after it.
fn inline_value(
    lines: &[Line<'_>],
    pos: usize,
    key_indent: usize,
    value: &str,
    depth: usize,
) -> Result<(Value, usize), String> {
    Ok(match value {
        "|" | "|+" | "|-" => scalar_block(lines, pos, key_indent, false, value),
        ">" | ">+" | ">-" => scalar_block(lines, pos, key_indent, true, value),
        _ if value.starts_with(['[', '{']) => (flow::parse_value(value, depth + 1)?, pos + 1),
        _ => (scalar::parse(value), pos + 1),
    })
}

fn scalar_block(
    lines: &[Line<'_>],
    pos: usize,
    key_indent: usize,
    folded: bool,
    indicator: &str,
) -> (Value, usize) {
    let (text, next) = block_scalar::collect(lines, pos + 1, key_indent, folded, indicator);
    (Value::String(text), next)
}

/// The value of a `key:` on the line at `pos`, whose text after the colon is
/// `written`: what is written there, or the block on the next lines.
fn entry_value(
    lines: &[Line<'_>],
    pos: usize,
    written: &str,
    indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let written = written.trim();
    if !written.is_empty() {
        return inline_value(lines, pos, indent, written, depth);
    }
    match lines.get(pos + 1) {
        Some(next) if takes_nested_value(next, indent) => parse(lines, pos + 1, depth + 1),
        _ => Ok((Value::Null, pos + 1)),
    }
}

/// Is `line` the start of the nested value of a `key:` at `key_indent`? A
/// deeper line is, and so is a sequence item at the key's own indent (`key:`
/// then `- item`), which YAML allows for a map's value.
fn takes_nested_value(line: &Line<'_>, key_indent: usize) -> bool {
    line.indent > key_indent || (line.indent == key_indent && is_item(line.content.trim_start()))
}

fn parse_map(
    lines: &[Line<'_>],
    start: usize,
    indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let mut map = Map::new();
    let mut pos = start;
    // Each pair takes a line at least, so the lines bound the loop.
    for _ in start..lines.len() {
        let Some(line) = lines.get(pos).filter(|line| line.indent >= indent) else {
            break;
        };
        if line.indent > indent {
            // A nested value is read by the call that takes it, so a deeper
            // line here is one nothing took.
            return Err(over_indented(lines, pos));
        }
        let Some((key, written)) = split_key_value(line.content.trim_start()) else {
            break;
        };
        let (value, next) = entry_value(lines, pos, written, indent, depth)?;
        map.insert(key_text(key), value);
        pos = next;
    }
    Ok((Value::Object(map), pos))
}

fn parse_sequence(
    lines: &[Line<'_>],
    start: usize,
    indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let mut items = Vec::new();
    let mut pos = start;
    for _ in start..lines.len() {
        let Some(line) = lines.get(pos).filter(|line| line.indent >= indent) else {
            break;
        };
        if line.indent > indent {
            return Err(over_indented(lines, pos));
        }
        let content = line.content.trim_start();
        if !is_item(content) {
            break;
        }
        let (item, next) = parse_item(lines, pos, content, indent, depth)?;
        items.push(item);
        pos = next;
    }
    Ok((Value::Array(items), pos))
}

/// The item whose dash starts `content`, the line at `pos`, in a sequence at
/// `indent`.
fn parse_item(
    lines: &[Line<'_>],
    pos: usize,
    content: &str,
    indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let after_dash = content.get(2..).unwrap_or_default();
    let written = after_dash.trim();
    if written.is_empty() {
        // A nested block under this item.
        return Ok(match lines.get(pos + 1) {
            Some(next) if next.indent > indent => parse(lines, pos + 1, depth + 1)?,
            _ => (Value::Null, pos + 1),
        });
    }
    if written.starts_with(['[', '{']) || is_block_indicator(written) {
        // `- [1]`, `- {a: 1}`, `- |`: the item's value is written after the
        // dash, and a block scalar's text is deeper than the dash.
        return inline_value(lines, pos, indent, written, depth);
    }
    if let Some((key, value)) = split_key_value(written) {
        // A map in this item starts where its first key does, which may be
        // more than one space after the dash.
        let item_indent = indent + content.len() - after_dash.trim_start().len();
        return item_map(lines, pos, (key, value), item_indent, depth);
    }
    Ok((scalar::parse(written), pos + 1))
}

/// A map that starts on its item's dash line, with `first` as its first pair.
/// It goes on with the pairs at `indent`, the column of that first key.
fn item_map(
    lines: &[Line<'_>],
    start: usize,
    first: (&str, &str),
    indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let mut map = Map::new();
    let mut pos = start;
    let (key, written) = first;
    // A key at the item's map indent is a sibling, not this key's value.
    let (value, next) = entry_value(lines, pos, written, indent, depth)?;
    map.insert(key_text(key), value);
    pos = next;
    for _ in start..lines.len() {
        let Some(line) = lines.get(pos).filter(|line| line.indent >= indent) else {
            break;
        };
        if line.indent > indent {
            // Nothing took this deeper line (`- a: &x` then `b: 1`).
            return Err(over_indented(lines, pos));
        }
        let Some((key, written)) = split_key_value(line.content.trim_start()) else {
            break;
        };
        let (value, next) = entry_value(lines, pos, written, indent, depth)?;
        map.insert(key_text(key), value);
        pos = next;
    }
    Ok((Value::Object(map), pos))
}
