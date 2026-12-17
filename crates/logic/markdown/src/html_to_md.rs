//! HTML as Markdown.

mod blocks;
mod lists;
mod table;
mod text;

use crate::html_parse::{HtmlNode, parse_html};

pub(crate) fn convert(html: &str) -> String {
    let mut out = String::new();
    render_nodes(&parse_html(html), &mut out, Context::default());
    text::clean_output(&out)
}

#[derive(Default, Clone, Copy)]
struct Context {
    /// Inside a `<pre>`, where whitespace is kept.
    in_pre: bool,
    /// The number of this `<li>` of an `<ol>`. `None` anywhere else.
    number: Option<usize>,
    /// Inside an `<li>`, whose content is written apart and indented, so a
    /// list or a quote in it ends with a blank line and starts on the next
    /// line, not after a blank one.
    in_item: bool,
    /// Inside an `<a>`, whose text is the label of a Markdown link.
    in_link: bool,
    /// How many lists the node is in.
    list_depth: usize,
}

fn render_nodes(nodes: &[HtmlNode], out: &mut String, context: Context) {
    for node in nodes {
        render_node(node, out, context);
    }
}

fn render_node(node: &HtmlNode, out: &mut String, context: Context) {
    match node {
        HtmlNode::Text(text) if context.in_pre => out.push_str(text),
        HtmlNode::Text(text) => text::push_text(text, out, context),
        HtmlNode::Element { tag, children, .. } => {
            if !blocks::render_block(tag, children, out, context) {
                render_inline(tag, node, out, context);
            }
        }
    }
}

/// The elements that sit in a line. Any other element is transparent.
fn render_inline(tag: &str, node: &HtmlNode, out: &mut String, context: Context) {
    let children = node.children();
    let mark = match tag {
        "strong" | "b" => "**",
        "em" | "i" => "_",
        "del" | "s" => "~~",
        _ => "",
    };
    match tag {
        "a" => {
            out.push('[');
            let label = Context {
                in_link: true,
                ..context
            };
            render_nodes(children, out, label);
            out.extend(["](", node.attr("href").unwrap_or(""), ")"]);
        }
        "img" => {
            let alt = node.attr("alt").unwrap_or("");
            let src = node.attr("src").unwrap_or("");
            out.extend(["![", alt, "](", src, ")"]);
        }
        // In a `<pre>` the fence already marks the code.
        "code" if !context.in_pre => {
            out.push('`');
            out.push_str(&node.text_content());
            out.push('`');
        }
        "br" => out.push('\n'),
        // Only the first `type` counts here; in a list item, any does.
        "input" if node.attr("type") == Some("checkbox") => out.push_str(checkbox(node)),
        "script" | "style" | "noscript" => {}
        // The marks go around the content. Other elements are transparent.
        _ => {
            out.push_str(mark);
            render_nodes(children, out, context);
            out.push_str(mark);
        }
    }
}

fn checkbox(node: &HtmlNode) -> &'static str {
    if node.attrs().iter().any(|(name, _)| name == "checked") {
        "[x]"
    } else {
        "[ ]"
    }
}
