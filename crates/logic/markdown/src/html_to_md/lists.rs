//! Lists. An item is written apart from the page and then indented under its
//! marker, so a nested list, a second paragraph, a code block or a quote stay
//! in it (#350).

use super::text::{ensure_blank_line, ensure_newline};
use super::{Context, checkbox, render_node};
use crate::html_parse::HtmlNode;

/// How many lists may be nested in one another before a deeper list stops
/// adding a marker and an indent: its items run on as lines of the item around
/// it. Every line of a nested item is indented once for each list around it,
/// so without a limit a deep tree (the parser keeps 256 levels) would write
/// hundreds of spaces before each line of its text. The Markdown to PDF
/// translator stops nesting at the same depth.
const MAX_LIST_DEPTH: usize = 16;

/// A list. Its items are the `li` elements: the blanks between them are not
/// items, and do not count in the numbering.
pub(super) fn render_list(
    children: &[HtmlNode],
    out: &mut String,
    context: Context,
    ordered: bool,
) {
    if context.in_item {
        ensure_newline(out);
    } else {
        ensure_blank_line(out);
    }
    // An empty item cannot follow a paragraph line: `a` with `-` under it is a
    // heading, and with `1.` under it one paragraph.
    let follows_line = out.lines().next_back().is_some_and(|line| !line.is_empty());
    let start = out.len();
    let mut number = 0;
    for child in children {
        let blank =
            matches!(child, HtmlNode::Text(text) if text.chars().all(|c| c.is_ascii_whitespace()));
        if blank {
            continue;
        }
        if child.tag() == Some("li") {
            number += 1;
        }
        let inside = Context {
            number: ordered.then_some(number),
            list_depth: context.list_depth + 1,
            ..context
        };
        render_node(child, out, inside);
    }
    let first = out.get(start..).and_then(|written| written.lines().next());
    if follows_line && matches!(first.map(str::trim_end), Some("-" | "1.")) {
        out.insert(start, '\n');
    }
    end_block_in_item(out, context);
}

/// A list or a quote in an item ends with a blank line: text right after it
/// would run on from its last line. One that nothing follows is trimmed.
pub(super) fn end_block_in_item(out: &mut String, context: Context) {
    if context.in_item {
        ensure_blank_line(out);
    }
}

/// An item: its marker, then its content, every line after the first
/// indented under the marker.
pub(super) fn render_item(children: &[HtmlNode], out: &mut String, context: Context) {
    let inside = Context {
        in_item: true,
        list_depth: context.list_depth,
        ..Context::default()
    };
    let mut inner = String::new();
    for child in children {
        if is_task_box(child) {
            inner.extend([checkbox(child), " "]);
        } else {
            render_node(child, &mut inner, inside);
        }
    }

    if context.list_depth > MAX_LIST_DEPTH {
        // Too deep to nest: the content stays, in the item around it.
        ensure_newline(out);
        let inner = inner.trim_matches([' ', '\n']);
        out.push_str(inner);
        ensure_newline(out);
        if inner
            .lines()
            .next_back()
            .is_some_and(|line| line.starts_with('>'))
        {
            // The next item would run on from the quote.
            out.push('\n');
        }
        return;
    }

    let marker = match context.number {
        Some(number) => format!("{number}. "),
        None => "- ".to_string(),
    };
    out.push_str(&marker);
    // The content starts right after the marker: a leading blank would push it
    // past the column the later lines are indented to, and a blank line (from
    // the blanks before a first paragraph) would leave the item empty.
    let inner = inner.trim_start_matches([' ', '\n']).trim_end();
    // `- ---` would be one divider, not an item that holds one.
    let inner = match inner.strip_prefix("---") {
        Some(rest) if rest.is_empty() || rest.starts_with('\n') => format!("***{rest}"),
        _ => inner.to_string(),
    };
    let indent = " ".repeat(marker.len());
    // `- - -` is a divider too: the content starts on the next line instead.
    let first = inner.lines().next().unwrap_or("");
    if context.number.is_none()
        && first.matches('-').count() > 1
        && first.chars().all(|c| matches!(c, '-' | ' '))
    {
        out.push('\n');
        out.push_str(&indent);
    }
    for (i, line) in inner.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
            if !line.is_empty() {
                out.push_str(&indent);
            }
        }
        out.push_str(line);
    }
    ensure_newline(out);
}

fn is_task_box(node: &HtmlNode) -> bool {
    node.tag() == Some("input")
        && node
            .attrs()
            .iter()
            .any(|(name, value)| name == "type" && value == "checkbox")
}
