//! The elements that take lines of their own.

use super::table::render_table;
use super::text::{ensure_blank_line, ensure_newline};
use super::{Context, checkbox, render_node, render_nodes};
use crate::html_parse::HtmlNode;

/// Renders `tag` if it is a block element, and says whether it was.
pub(super) fn render_block(
    tag: &str,
    children: &[HtmlNode],
    out: &mut String,
    context: Context,
) -> bool {
    match tag {
        "pre" => render_pre(children, out, context),
        "ul" | "ol" => render_list(children, out, context, tag == "ol"),
        "li" => render_item(children, out, context),
        "blockquote" => render_quote(children, out, context),
        "hr" => {
            ensure_blank_line(out);
            out.push_str("---\n");
        }
        "table" => {
            ensure_blank_line(out);
            render_table(children, out);
        }
        _ => {
            let Some(marks) = text_block_marks(tag) else {
                return false;
            };
            // Written here, not in a function of its own, which would take
            // call stack at every level of nesting.
            ensure_blank_line(out);
            out.push_str(marks);
            render_nodes(children, out, context);
            ensure_newline(out);
            out.push('\n');
        }
    }
    true
}

/// What goes before the content of a heading or a paragraph.
fn text_block_marks(tag: &str) -> Option<&'static str> {
    match tag {
        "h1" => Some("# "),
        "h2" => Some("## "),
        "h3" => Some("### "),
        "h4" => Some("#### "),
        "h5" => Some("##### "),
        "h6" => Some("###### "),
        "p" => Some(""),
        _ => None,
    }
}

/// A fence around the first `<code>` child, which names the language, or
/// around everything when there is none.
fn render_pre(children: &[HtmlNode], out: &mut String, context: Context) {
    ensure_blank_line(out);
    let code = children.iter().find(|child| child.tag() == Some("code"));
    let language = code
        .and_then(|code| code.attr("class"))
        .and_then(|class| class.strip_prefix("language-"));
    out.extend(["```", language.unwrap_or(""), "\n"]);
    let inside = Context {
        in_pre: true,
        ..context
    };
    render_nodes(code.map_or(children, HtmlNode::children), out, inside);
    ensure_newline(out);
    out.push_str("```\n");
}

/// In an `<ol>`, every child counts towards the numbers, whitespace between
/// the items included.
fn render_list(children: &[HtmlNode], out: &mut String, context: Context, ordered: bool) {
    ensure_blank_line(out);
    for (child, number) in children.iter().zip(1..) {
        let inside = Context {
            number: ordered.then_some(number),
            ..context
        };
        render_node(child, out, inside);
    }
}

/// An item's content starts afresh: it keeps neither the list's number nor a
/// surrounding `<pre>`.
fn render_item(children: &[HtmlNode], out: &mut String, context: Context) {
    match context.number {
        Some(number) => out.extend([&number.to_string(), ". "]),
        None => out.push_str("- "),
    }
    for child in children {
        if is_task_box(child) {
            out.extend([checkbox(child), " "]);
        } else {
            render_node(child, out, Context::default());
        }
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

fn render_quote(children: &[HtmlNode], out: &mut String, context: Context) {
    ensure_blank_line(out);
    let mut inner = String::new();
    render_nodes(children, &mut inner, context);
    for line in inner.trim().lines() {
        out.extend(["> ", line, "\n"]);
    }
}
