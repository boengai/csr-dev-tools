//! The blocks as HTML.

use crate::block::{Block, ListItem};
use crate::inline::{Inline, parse_inline};
use crate::sanitize::{escape_html, sanitize_html, sanitize_url};

pub(crate) fn blocks_to_html(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        render_block(block, &mut out);
    }
    out
}

fn render_block(block: &Block, out: &mut String) {
    match block {
        Block::Heading { level, content } => {
            render_element(&format!("h{level}"), content, out);
        }
        Block::Paragraph { content } => render_element("p", content, out),
        Block::Code { language, content } => render_code_block(language, content, out),
        Block::Blockquote { children } => {
            out.push_str("<blockquote>\n");
            for child in children {
                render_block(child, out);
            }
            out.push_str("</blockquote>\n");
        }
        Block::UnorderedList { items } => {
            out.push_str("<ul>\n");
            render_list_items(items, out);
            out.push_str("</ul>\n");
        }
        Block::OrderedList { start, items } => {
            if *start == 1 {
                out.push_str("<ol>\n");
            } else {
                out.extend(["<ol start=\"", &start.to_string(), "\">\n"]);
            }
            render_list_items(items, out);
            out.push_str("</ol>\n");
        }
        Block::ThematicBreak => out.push_str("<hr />\n"),
        Block::RawHtml { content } => {
            let sanitized = sanitize_html(content);
            if !sanitized.trim().is_empty() {
                out.push_str(&sanitized);
                out.push('\n');
            }
        }
        Block::Table { headers, rows } => render_table(headers, rows, out),
    }
}

/// `<tag>`, the content's inline marks, `</tag>` and a line end.
fn render_element(tag: &str, content: &str, out: &mut String) {
    render_wrapped(tag, &parse_inline(content), out);
    out.push('\n');
}

fn render_wrapped(tag: &str, children: &[Inline], out: &mut String) {
    out.extend(["<", tag, ">"]);
    render_inlines(children, out);
    out.extend(["</", tag, ">"]);
}

fn render_code_block(language: &str, content: &str, out: &mut String) {
    if language.is_empty() {
        out.push_str("<pre><code>");
    } else {
        out.extend([
            "<pre><code class=\"language-",
            &escape_html(language),
            "\">",
        ]);
    }
    out.push_str(&escape_html(content));
    out.push_str("</code></pre>\n");
}

fn render_table(headers: &[String], rows: &[Vec<String>], out: &mut String) {
    out.push_str("<table>\n<thead>\n<tr>\n");
    for header in headers {
        render_element("th", header, out);
    }
    out.push_str("</tr>\n</thead>\n<tbody>\n");
    for row in rows {
        out.push_str("<tr>\n");
        for cell in row {
            render_element("td", cell, out);
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
}

fn render_list_items(items: &[ListItem], out: &mut String) {
    for item in items {
        out.push_str("<li>");
        match item.checked {
            Some(true) => out.push_str("<input type=\"checkbox\" disabled checked /> "),
            Some(false) => out.push_str("<input type=\"checkbox\" disabled /> "),
            None => {}
        }
        render_inlines(&parse_inline(&item.content), out);
        out.push_str("</li>\n");
    }
}

fn render_inlines(inlines: &[Inline], out: &mut String) {
    for inline in inlines {
        render_inline(inline, out);
    }
}

fn render_inline(inline: &Inline, out: &mut String) {
    match inline {
        Inline::Text(text) => out.push_str(&escape_html(text)),
        Inline::Strong(children) => render_wrapped("strong", children, out),
        Inline::Emphasis(children) => render_wrapped("em", children, out),
        Inline::Strikethrough(children) => render_wrapped("del", children, out),
        Inline::Code(code) => out.extend(["<code>", &escape_html(code), "</code>"]),
        Inline::Link { text, url } => {
            out.extend(["<a href=\"", &escape_html(&sanitize_url(url)), "\">"]);
            render_inlines(text, out);
            out.push_str("</a>");
        }
        Inline::Image { alt, src } => {
            let src = escape_html(&sanitize_url(src));
            out.extend(["<img src=\"", &src, "\" alt=\"", &escape_html(alt), "\" />"]);
        }
        Inline::LineBreak => out.push_str("<br />\n"),
    }
}
