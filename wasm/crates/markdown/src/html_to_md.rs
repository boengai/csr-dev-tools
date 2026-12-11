/// Convert HTML to Markdown.
use crate::html_parse::{parse_html, HtmlNode};

/// Convert an HTML string to a Markdown string.
pub fn convert(html: &str) -> String {
    let nodes = parse_html(html);
    let mut out = String::new();
    for node in &nodes {
        convert_node(node, &mut out, &Context::default());
    }
    clean_output(&out)
}

/// How many lists may be nested in one another before a deeper list stops
/// adding a marker and an indent: its items run on as lines of the item
/// around it. Every line of a nested item is indented once for each list
/// around it, so without a limit a deep tree (the parser allows 256 levels)
/// would write hundreds of spaces before each line of its text. The Markdown
/// to PDF translator stops nesting at the same depth.
const MAX_LIST_DEPTH: usize = 16;

#[derive(Default, Clone)]
struct Context {
    /// Inside a <pre> block — preserve whitespace
    in_pre: bool,
    /// Current list type for <li> rendering
    list_type: Option<ListType>,
    /// Current ordered list counter
    list_counter: u32,
    /// Inside an <li>, whose content is written apart and indented, so a list
    /// in it starts on the next line, not after a blank one.
    in_item: bool,
    /// Inside an <a>, whose text is the label of a Markdown link.
    in_link: bool,
    /// How many lists the node is in.
    list_depth: usize,
}

#[derive(Clone)]
enum ListType {
    Unordered,
    Ordered,
}

fn convert_node(node: &HtmlNode, out: &mut String, ctx: &Context) {
    match node {
        HtmlNode::Text(text) => {
            if ctx.in_pre {
                out.push_str(text);
            } else {
                // Collapse whitespace for inline text
                let collapsed = collapse_whitespace(text);
                let text = collapsed.trim_start_matches(' ');
                // At the start of a block `[a]: b` is a link definition, which
                // shows nothing. The label, or the colon, may be in a later
                // element.
                let opens_label = text.starts_with('[')
                    && text.split_once(']').is_none_or(|(_, rest)| rest.is_empty() || rest.starts_with(':'));
                if opens_label && starts_block(out, ctx) {
                    out.push_str(&collapsed[..collapsed.len() - text.len()]);
                    out.push('\\');
                    out.push_str(text);
                } else {
                    out.push_str(&collapsed);
                }
            }
        }
        HtmlNode::Element { tag, children, .. } => {
            convert_element(tag, node, children, out, ctx);
        }
    }
}

/// Does what is written next start a block? After a single line break it may:
/// a heading or a divider ends there. In a link's label it does not, and the
/// brackets of the label have to stay in pairs.
fn starts_block(out: &str, ctx: &Context) -> bool {
    let before = out.trim_end_matches(' ');
    before.is_empty() || before.ends_with("\n\n") || (before.ends_with('\n') && !ctx.in_link)
}

fn convert_element(
    tag: &str,
    node: &HtmlNode,
    children: &[HtmlNode],
    out: &mut String,
    ctx: &Context,
) {
    match tag {
        "h1" => render_heading(1, children, out, ctx),
        "h2" => render_heading(2, children, out, ctx),
        "h3" => render_heading(3, children, out, ctx),
        "h4" => render_heading(4, children, out, ctx),
        "h5" => render_heading(5, children, out, ctx),
        "h6" => render_heading(6, children, out, ctx),

        "p" => {
            ensure_blank_line(out);
            render_children(children, out, ctx);
            ensure_newline(out);
            out.push('\n');
        }

        "strong" | "b" => {
            out.push_str("**");
            render_children(children, out, ctx);
            out.push_str("**");
        }

        "em" | "i" => {
            out.push_str("_");
            render_children(children, out, ctx);
            out.push_str("_");
        }

        "a" => {
            let href = node.attr("href").unwrap_or("");
            out.push('[');
            render_children(children, out, &Context { in_link: true, ..ctx.clone() });
            out.push_str("](");
            out.push_str(href);
            out.push(')');
        }

        "img" => {
            let src = node.attr("src").unwrap_or("");
            let alt = node.attr("alt").unwrap_or("");
            out.push_str("![");
            out.push_str(alt);
            out.push_str("](");
            out.push_str(src);
            out.push(')');
        }

        "code" => {
            // Check if parent is <pre> — if so, this is a fenced code block
            // We handle pre+code in the "pre" arm, so here just inline code
            if ctx.in_pre {
                render_children(children, out, ctx);
            } else {
                out.push('`');
                let text = collect_text(children);
                out.push_str(&text);
                out.push('`');
            }
        }

        "pre" => {
            ensure_blank_line(out);
            // Check if first child is <code>
            let code_child = children.iter().find(|c| c.tag() == Some("code"));
            if let Some(code_node) = code_child {
                // Extract language from class="language-xxx"
                let lang = code_node
                    .attr("class")
                    .and_then(|c| c.strip_prefix("language-"))
                    .unwrap_or("");
                out.push_str("```");
                out.push_str(lang);
                out.push('\n');
                let mut pre_ctx = ctx.clone();
                pre_ctx.in_pre = true;
                render_children(code_node.children(), out, &pre_ctx);
                ensure_newline(out);
                out.push_str("```\n");
            } else {
                out.push_str("```\n");
                let mut pre_ctx = ctx.clone();
                pre_ctx.in_pre = true;
                render_children(children, out, &pre_ctx);
                ensure_newline(out);
                out.push_str("```\n");
            }
        }

        "ul" => render_list(ListType::Unordered, children, out, ctx),
        "ol" => render_list(ListType::Ordered, children, out, ctx),
        "li" => render_item(children, out, ctx),

        "blockquote" => {
            ensure_blank_line(out);
            let mut inner = String::new();
            render_children(children, &mut inner, ctx);
            let inner = inner.trim();
            for line in inner.lines() {
                out.push_str("> ");
                out.push_str(line);
                out.push('\n');
            }
            end_block_in_item(out, ctx);
        }

        "br" => {
            out.push('\n');
        }

        "hr" => {
            ensure_blank_line(out);
            out.push_str("---\n");
        }

        "del" | "s" => {
            out.push_str("~~");
            render_children(children, out, ctx);
            out.push_str("~~");
        }

        "table" => {
            ensure_blank_line(out);
            render_table(children, out);
        }

        "thead" | "tbody" | "tfoot" | "tr" | "th" | "td" => {
            // These are handled by render_table; if encountered standalone, render children
            render_children(children, out, ctx);
        }

        "input" => {
            let is_checkbox = node.attr("type").is_some_and(|v| v == "checkbox");
            if is_checkbox {
                let checked = match node {
                    HtmlNode::Element { attrs, .. } => attrs.iter().any(|(k, _)| k == "checked"),
                    _ => false,
                };
                if checked {
                    out.push_str("[x]");
                } else {
                    out.push_str("[ ]");
                }
            }
        }

        // Transparent containers — just render children
        "div" | "section" | "article" | "main" | "header" | "footer" | "nav" | "aside"
        | "span" | "body" | "html" | "head" | "figure" | "figcaption" | "details" | "summary"
        | "mark" | "small" | "sub" | "sup" | "abbr" | "cite" | "dfn" | "time" | "var"
        | "samp" | "kbd" | "ruby" | "rt" | "rp" | "bdi" | "bdo" | "wbr" | "data"
        | "dl" | "dt" | "dd" | "address" | "hgroup" | "search" => {
            render_children(children, out, ctx);
        }

        // Skip script/style
        "script" | "style" | "noscript" => {}

        // Unknown tags — render children
        _ => {
            render_children(children, out, ctx);
        }
    }
}

/// A list. Its items are the `li` elements: the blanks between them are not
/// items, and do not count in the numbering.
fn render_list(kind: ListType, children: &[HtmlNode], out: &mut String, ctx: &Context) {
    if ctx.in_item {
        ensure_newline(out);
    } else {
        ensure_blank_line(out);
    }
    let start = out.len();
    let mut list_ctx = ctx.clone();
    list_ctx.list_type = Some(kind);
    list_ctx.list_counter = 0;
    list_ctx.list_depth += 1;
    for child in children {
        match child {
            HtmlNode::Text(text) if text.chars().all(|c| c.is_ascii_whitespace()) => {}
            _ => {
                if child.tag() == Some("li") {
                    list_ctx.list_counter += 1;
                }
                convert_node(child, out, &list_ctx);
            }
        }
    }
    // An empty item cannot follow a paragraph line: `a` with `-` under it is a
    // heading, and with `1.` under it one paragraph.
    let first = out[start..].lines().next().unwrap_or("").trim_end();
    if start > 0 && !out[..start].ends_with("\n\n") && matches!(first, "-" | "1.") {
        out.insert(start, '\n');
    }
    end_block_in_item(out, ctx);
}

/// A list or a quote in an item ends with a blank line: text right after it
/// would run on from its last line. One that nothing follows is trimmed.
fn end_block_in_item(out: &mut String, ctx: &Context) {
    if ctx.in_item {
        ensure_blank_line(out);
    }
}

/// An item: its marker, then its content, written apart so that every line
/// after the first can be indented under the marker. That keeps a nested
/// list, a second paragraph, a code block or a quote in the item.
fn render_item(children: &[HtmlNode], out: &mut String, ctx: &Context) {
    let nests = ctx.list_depth <= MAX_LIST_DEPTH;
    let item_ctx = Context { in_item: true, list_depth: ctx.list_depth, ..Context::default() };

    let mut inner = String::new();
    for child in children {
        if let HtmlNode::Element { tag, attrs, .. } = child {
            if tag == "input" {
                let is_checkbox = attrs.iter().any(|(k, v)| k == "type" && v == "checkbox");
                if is_checkbox {
                    let checked = attrs.iter().any(|(k, _)| k == "checked");
                    inner.push_str(if checked { "[x] " } else { "[ ] " });
                    continue;
                }
            }
        }
        convert_node(child, &mut inner, &item_ctx);
    }

    if !nests {
        // Too deep to nest: the content stays, in the item around it.
        ensure_newline(out);
        let inner = inner.trim_matches([' ', '\n']);
        out.push_str(inner);
        ensure_newline(out);
        if inner.lines().next_back().is_some_and(|line| line.starts_with('>')) {
            // The next item would run on from the quote.
            out.push('\n');
        }
        return;
    }

    let marker = match &ctx.list_type {
        Some(ListType::Ordered) => format!("{}. ", ctx.list_counter),
        _ => "- ".to_string(),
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
    if marker == "- " && first.matches('-').count() > 1 && first.chars().all(|c| matches!(c, '-' | ' ')) {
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

fn render_heading(level: u8, children: &[HtmlNode], out: &mut String, ctx: &Context) {
    ensure_blank_line(out);
    for _ in 0..level {
        out.push('#');
    }
    out.push(' ');
    render_children(children, out, ctx);
    ensure_newline(out);
    out.push('\n');
}

fn render_children(children: &[HtmlNode], out: &mut String, ctx: &Context) {
    for child in children {
        convert_node(child, out, ctx);
    }
}

fn collect_text(nodes: &[HtmlNode]) -> String {
    nodes.iter().map(|n| n.text_content()).collect()
}

fn render_table(children: &[HtmlNode], out: &mut String) {
    let mut header_cells: Vec<String> = Vec::new();
    let mut body_rows: Vec<Vec<String>> = Vec::new();

    // Collect thead rows and tbody rows
    for child in children {
        match child.tag() {
            Some("thead") => {
                for tr in child.children() {
                    if tr.tag() == Some("tr") {
                        let row = extract_row_cells(tr);
                        if header_cells.is_empty() {
                            header_cells = row;
                        }
                    }
                }
            }
            Some("tbody") => {
                for tr in child.children() {
                    if tr.tag() == Some("tr") {
                        body_rows.push(extract_row_cells(tr));
                    }
                }
            }
            Some("tfoot") => {
                for tr in child.children() {
                    if tr.tag() == Some("tr") {
                        body_rows.push(extract_row_cells(tr));
                    }
                }
            }
            Some("tr") => {
                let row = extract_row_cells(child);
                if header_cells.is_empty() {
                    header_cells = row;
                } else {
                    body_rows.push(row);
                }
            }
            _ => {}
        }
    }

    if header_cells.is_empty() && body_rows.is_empty() {
        return;
    }

    // If no headers but we have rows, use first row as header
    if header_cells.is_empty() && !body_rows.is_empty() {
        header_cells = body_rows.remove(0);
    }

    // Render header
    out.push('|');
    for cell in &header_cells {
        out.push(' ');
        out.push_str(cell.trim());
        out.push_str(" |");
    }
    out.push('\n');

    // Separator
    out.push('|');
    for _ in &header_cells {
        out.push_str(" --- |");
    }
    out.push('\n');

    // Body rows
    for row in &body_rows {
        out.push('|');
        for (i, cell) in row.iter().enumerate() {
            out.push(' ');
            out.push_str(cell.trim());
            out.push_str(" |");
            let _ = i;
        }
        out.push('\n');
    }
}

fn extract_row_cells(tr: &HtmlNode) -> Vec<String> {
    let mut cells = Vec::new();
    for child in tr.children() {
        match child.tag() {
            Some("th") | Some("td") => {
                let mut cell_out = String::new();
                render_children(child.children(), &mut cell_out, &Context::default());
                cells.push(cell_out);
            }
            _ => {}
        }
    }
    cells
}

fn ensure_newline(out: &mut String) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

fn ensure_blank_line(out: &mut String) {
    if out.is_empty() {
        return;
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
}

fn collapse_whitespace(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut last_was_ws = false;
    for c in s.chars() {
        if c.is_ascii_whitespace() {
            if !last_was_ws {
                result.push(' ');
                last_was_ws = true;
            }
        } else {
            result.push(c);
            last_was_ws = false;
        }
    }
    result
}

fn clean_output(s: &str) -> String {
    let mut result = String::new();
    let mut blank_count = 0;

    for line in s.lines() {
        let trimmed_right = line.trim_end();
        if trimmed_right.is_empty() {
            blank_count += 1;
            if blank_count <= 1 {
                result.push('\n');
            }
        } else {
            blank_count = 0;
            result.push_str(trimmed_right);
            result.push('\n');
        }
    }

    // Trim leading/trailing whitespace
    let trimmed = result.trim().to_string();
    if trimmed.is_empty() {
        trimmed
    } else {
        format!("{}\n", trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_conversion() {
        let md = convert("<h1>Hello</h1>");
        assert!(md.contains("# Hello"), "got: {}", md);
    }

    #[test]
    fn test_bold_italic() {
        let md = convert("<strong>bold</strong>");
        assert!(md.contains("**bold**"), "got: {}", md);

        let md = convert("<em>italic</em>");
        assert!(md.contains("_italic_"), "got: {}", md);
    }

    #[test]
    fn test_link_conversion() {
        let md = convert("<a href=\"url\">link</a>");
        assert!(md.contains("[link](url)"), "got: {}", md);
    }

    #[test]
    fn test_image_conversion() {
        let md = convert("<img src=\"test.png\" alt=\"Test image\">");
        assert!(md.contains("![Test image](test.png)"), "got: {}", md);
    }

    #[test]
    fn test_table_conversion() {
        let html = "<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>John</td><td>30</td></tr></tbody></table>";
        let md = convert(html);
        assert!(md.contains("| Name | Age |"), "got: {}", md);
        assert!(md.contains("| John | 30 |"), "got: {}", md);
    }

    // ---- Lists (#350) ----

    #[test]
    fn a_nested_list_stays_nested() {
        // It used to come out flat: `- parent\n\n- child`.
        assert_eq!(
            convert("<ul><li>parent<ul><li>child</li></ul></li></ul>"),
            "- parent\n  - child\n"
        );
        assert_eq!(
            convert("<ol><li>parent<ol><li>child</li></ol></li><li>next</li></ol>"),
            "1. parent\n   1. child\n2. next\n"
        );
    }

    #[test]
    fn lists_of_both_kinds_nest_in_each_other() {
        assert_eq!(
            convert("<ol><li>a<ul><li>b<ol><li>c</li></ol></li></ul></li><li>d</li></ol>"),
            "1. a\n   - b\n     1. c\n2. d\n"
        );
        assert_eq!(
            convert("<ul><li>a<ol><li>b</li><li>c</li></ol></li><li>d</li></ul>"),
            "- a\n  1. b\n  2. c\n- d\n"
        );
    }

    #[test]
    fn a_sublist_in_an_item_that_starts_with_it_nests() {
        assert_eq!(convert("<ul><li><ul><li>x</li></ul></li></ul>"), "- - x\n");
    }

    #[test]
    fn an_item_is_indented_past_a_two_digit_number() {
        let items: String = (1..=10)
            .map(|i| if i == 10 { "<li>ten<ul><li>sub</li></ul></li>".to_string() } else { format!("<li>{i}</li>") })
            .collect();
        let md = convert(&format!("<ol>{items}</ol>"));
        assert!(md.contains("\n10. ten\n    - sub\n"), "got: {md:?}");
    }

    #[test]
    fn whitespace_between_list_tags_is_not_an_item() {
        // A pretty-printed list counted its blanks as items (`2.`, `4.`) and
        // put a space before each marker.
        assert_eq!(convert("<ol>\n<li>a</li>\n<li>b</li>\n</ol>"), "1. a\n2. b\n");
        assert_eq!(
            convert("<ul>\n  <li>a\n    <ul>\n      <li>b</li>\n    </ul>\n  </li>\n  <li>c</li>\n</ul>"),
            "- a\n  - b\n- c\n"
        );
    }

    #[test]
    fn blocks_in_an_item_stay_in_the_item() {
        assert_eq!(convert("<ul><li><p>a</p></li><li><p>b</p></li></ul>"), "- a\n- b\n");
        assert_eq!(convert("<ul><li><p>a</p><p>b</p></li><li>c</li></ul>"), "- a\n\n  b\n- c\n");
        assert_eq!(
            convert("<ul><li>a<pre><code>x\n\ny</code></pre></li></ul>"),
            "- a\n\n  ```\n  x\n\n  y\n  ```\n"
        );
        assert_eq!(convert("<ul><li>a<blockquote>q</blockquote></li></ul>"), "- a\n\n  > q\n");
        assert_eq!(convert("<ul><li>a<br>b</li></ul>"), "- a\n  b\n");
        // Pretty-printed: the blanks before the first block are not a line.
        assert_eq!(convert("<ul>\n<li>\n  <p>a</p>\n  <p>b</p>\n</li>\n</ul>"), "- a\n\n  b\n");
        assert_eq!(convert("<ol>\n<li>\n  <pre><code>x</code></pre>\n</li>\n</ol>"), "1. ```\n   x\n   ```\n");
        assert_eq!(convert("<ul><li>\n<ul>\n<li>\n<p>a</p>\n</li>\n</ul>\n</li></ul>"), "- - a\n");
        assert_eq!(convert("<ul><li><input type=\"checkbox\" checked> done</li></ul>"), "- [x]  done\n");
    }

    #[test]
    fn text_after_a_sublist_or_a_quote_is_not_part_of_it() {
        // Without the blank line the text runs on from the last line of the
        // sublist or the quote.
        assert_eq!(
            convert("<ul><li>a<ul><li>b</li></ul>tail</li><li>c</li></ul>"),
            "- a\n  - b\n\n  tail\n- c\n"
        );
        assert_eq!(convert("<ul><li><blockquote>q</blockquote>tail</li></ul>"), "- > q\n\n  tail\n");
        // Nothing follows: no blank line.
        assert_eq!(convert("<ul><li>a<ul><li>b</li></ul> </li><li>c</li></ul>"), "- a\n  - b\n- c\n");
    }

    #[test]
    fn text_that_reads_as_a_link_definition_is_escaped() {
        // A definition shows nothing, so the text would be lost.
        assert_eq!(
            convert("<ul><li><blockquote>q</blockquote>[Status]: pending</li></ul>"),
            "- > q\n\n  \\[Status]: pending\n"
        );
        assert_eq!(
            convert("<ul><li>a<ul><li>b</li></ul> [Status]: pending</li></ul>"),
            "- a\n  - b\n\n   \\[Status]: pending\n"
        );
        assert_eq!(convert("<p>[1]: x</p>"), "\\[1]: x\n");
        // The label may end in a later element.
        assert_eq!(convert("<p>[<b>Status</b>]: x</p>"), "\\[**Status**]: x\n");
        assert_eq!(convert("<p><span>[Status]</span>: x</p>"), "\\[Status]: x\n");
        // A paragraph in a link is a block of its own.
        assert!(convert("<a href=\"u\"><p>[Status]: x</p><p>y</p></a>").contains("\n\\[Status]: x\n"));
        // In a link's label the escape would leave `]` to end the label.
        assert_eq!(convert("<a href=\"u\">Status<br>[UTC]: noon</a>"), "[Status\n[UTC]: noon](u)\n");
        // Not at the start of a block, or not a definition.
        assert_eq!(convert("<p>see [1]: x</p><p>[note] x</p>"), "see [1]: x\n\n[note] x\n");
        assert_eq!(convert("<p><a href=\"u\">t</a>: x</p>"), "[t](u): x\n");
        assert_eq!(convert("<pre>[1]: x</pre>"), "```\n[1]: x\n```\n");
    }

    #[test]
    fn many_blank_spans_are_read_in_linear_time() {
        let started = std::time::Instant::now();
        convert(&format!("<p>{}</p>", "<span> </span>".repeat(200_000)));
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "{:?}", started.elapsed());
    }

    #[test]
    fn an_item_after_a_quote_past_the_cap_is_not_part_of_the_quote() {
        let html = format!(
            "{}<blockquote>q</blockquote></li><li>next{}",
            "<ul><li>".repeat(MAX_LIST_DEPTH + 1),
            "</li></ul>".repeat(MAX_LIST_DEPTH + 1)
        );
        let md = convert(&html);
        let lines: Vec<&str> = md.lines().map(str::trim).collect();
        assert!(lines[0].ends_with("> q") && lines[1].is_empty() && lines[2] == "next", "got {md:?}");
    }

    #[test]
    fn a_sublist_that_starts_with_an_empty_item_is_not_a_heading() {
        // `a` with `-` under it is a heading, and an empty item cannot follow
        // a paragraph without a blank line.
        assert_eq!(convert("<ul><li>a<ul><li></li><li>b</li></ul></li></ul>"), "- a\n\n  -\n  - b\n");
        assert_eq!(convert("<ul><li>a<ol><li> </li><li>b</li></ol></li></ul>"), "- a\n\n  1.\n  2. b\n");
        assert_eq!(convert("<ul><li><ul><li></li></ul></li></ul>"), "- -\n");
    }

    #[test]
    fn three_markers_on_one_line_are_not_a_divider() {
        // `- - -` is a divider, so the outer item's content starts below it.
        assert_eq!(
            convert("<ul><li><ul><li><ul><li></li><li>x</li></ul></li></ul></li></ul>"),
            "-\n  - -\n    - x\n"
        );
        assert_eq!(
            convert("<ul><li><ul><li><ul><li><ul><li></li></ul></li></ul></li></ul></li></ul>"),
            "- -\n    - -\n"
        );
        assert_eq!(convert("<ul><li><ul><li><ul><li>x</li></ul></li></ul></li></ul>"), "- - - x\n");
    }

    #[test]
    fn a_rule_that_starts_an_item_stays_in_it() {
        // `- ---` is one divider across the page, not an item.
        assert_eq!(convert("<ul><li>\n<hr>a</li></ul>"), "- ***\n  a\n");
        assert_eq!(convert("<ol><li><hr></li></ol>"), "1. ***\n");
    }

    #[test]
    fn a_list_in_a_quote_or_a_table_cell_is_as_before() {
        assert_eq!(convert("<blockquote><ul><li>a<ul><li>b</li></ul></li></ul></blockquote>"), "> - a\n>   - b\n");
        assert_eq!(convert("<table><tr><td><ul><li>a</li></ul></td></tr></table>"), "| - a |\n| --- |\n");
    }

    #[test]
    fn lists_nested_past_the_cap_keep_their_text_and_stop_indenting() {
        let depth = MAX_LIST_DEPTH + 10;
        let html = format!("{}x{}", "<ul><li>a".repeat(depth), "</li></ul>".repeat(depth));
        let md = convert(&html);
        // One marker for each level up to the cap, then the text of the rest.
        assert_eq!(md.matches("- ").count(), MAX_LIST_DEPTH, "got: {md:?}");
        assert_eq!(md.matches('a').count(), depth, "got: {md:?}");
        assert!(md.contains('x'));
        let widest = md.lines().map(|l| l.len() - l.trim_start().len()).max().unwrap();
        assert_eq!(widest, 2 * MAX_LIST_DEPTH, "got: {md:?}");
    }
}
