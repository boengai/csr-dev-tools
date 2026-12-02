use crate::block::{Block, ListItem};
use crate::inline::{parse_inline, Inline};

/// Render block AST to sanitized HTML.
pub fn blocks_to_html(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        render_block(block, &mut out);
    }
    out
}

fn render_block(block: &Block, out: &mut String) {
    match block {
        Block::Heading { level, content } => {
            let tag = format!("h{}", level.min(&6));
            out.push_str(&format!("<{}>", tag));
            render_inlines(&parse_inline(content), out);
            out.push_str(&format!("</{}>", tag));
            out.push('\n');
        }
        Block::Paragraph { content } => {
            out.push_str("<p>");
            render_inlines(&parse_inline(content), out);
            out.push_str("</p>");
            out.push('\n');
        }
        Block::CodeBlock { language, content } => {
            if language.is_empty() {
                out.push_str("<pre><code>");
            } else {
                out.push_str(&format!("<pre><code class=\"language-{}\">", escape_html(language)));
            }
            out.push_str(&escape_html(content));
            out.push_str("</code></pre>");
            out.push('\n');
        }
        Block::Blockquote { children } => {
            out.push_str("<blockquote>\n");
            for child in children {
                render_block(child, out);
            }
            out.push_str("</blockquote>\n");
        }
        Block::UnorderedList { items } => {
            out.push_str("<ul>\n");
            for item in items {
                render_list_item(item, out);
            }
            out.push_str("</ul>\n");
        }
        Block::OrderedList { start, items } => {
            if *start == 1 {
                out.push_str("<ol>\n");
            } else {
                out.push_str(&format!("<ol start=\"{}\">\n", start));
            }
            for item in items {
                render_list_item(item, out);
            }
            out.push_str("</ol>\n");
        }
        Block::ThematicBreak => {
            out.push_str("<hr />\n");
        }
        Block::HtmlBlock { content } => {
            let sanitized = sanitize_html(content);
            if !sanitized.trim().is_empty() {
                out.push_str(&sanitized);
                out.push('\n');
            }
        }
        Block::Table { headers, rows } => {
            out.push_str("<table>\n<thead>\n<tr>\n");
            for h in headers {
                out.push_str("<th>");
                render_inlines(&parse_inline(h), out);
                out.push_str("</th>\n");
            }
            out.push_str("</tr>\n</thead>\n<tbody>\n");
            for row in rows {
                out.push_str("<tr>\n");
                for cell in row {
                    out.push_str("<td>");
                    render_inlines(&parse_inline(cell), out);
                    out.push_str("</td>\n");
                }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody>\n</table>\n");
        }
    }
}

fn render_list_item(item: &ListItem, out: &mut String) {
    out.push_str("<li>");
    if let Some(checked) = item.checked {
        if checked {
            out.push_str("<input type=\"checkbox\" disabled checked /> ");
        } else {
            out.push_str("<input type=\"checkbox\" disabled /> ");
        }
    }
    render_inlines(&parse_inline(&item.content), out);
    for child in &item.children {
        render_block(child, out);
    }
    out.push_str("</li>\n");
}

fn render_inlines(inlines: &[Inline], out: &mut String) {
    for inline in inlines {
        render_inline(inline, out);
    }
}

fn render_inline(inline: &Inline, out: &mut String) {
    match inline {
        Inline::Text(t) => out.push_str(&escape_html(t)),
        Inline::Strong(children) => {
            out.push_str("<strong>");
            render_inlines(children, out);
            out.push_str("</strong>");
        }
        Inline::Emphasis(children) => {
            out.push_str("<em>");
            render_inlines(children, out);
            out.push_str("</em>");
        }
        Inline::Code(code) => {
            out.push_str("<code>");
            out.push_str(&escape_html(code));
            out.push_str("</code>");
        }
        Inline::Link { text, url, title } => {
            let safe_url = sanitize_url(url);
            match title {
                Some(t) => out.push_str(&format!(
                    "<a href=\"{}\" title=\"{}\">",
                    escape_attr(&safe_url),
                    escape_attr(t)
                )),
                None => out.push_str(&format!("<a href=\"{}\">", escape_attr(&safe_url))),
            }
            render_inlines(text, out);
            out.push_str("</a>");
        }
        Inline::Image { alt, src } => {
            let safe_src = sanitize_url(src);
            out.push_str(&format!(
                "<img src=\"{}\" alt=\"{}\" />",
                escape_attr(&safe_src),
                escape_attr(alt)
            ));
        }
        Inline::LineBreak => {
            out.push_str("<br />\n");
        }
        Inline::Strikethrough(children) => {
            out.push_str("<del>");
            render_inlines(children, out);
            out.push_str("</del>");
        }
    }
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

fn escape_attr(s: &str) -> String {
    escape_html(s)
}

/// Sanitize a URL: neuter javascript: and data: URIs.
fn sanitize_url(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("data:") {
        "#".to_string()
    } else {
        url.to_string()
    }
}

/// Sanitize HTML content by stripping dangerous tags and attributes.
///
/// Every scan below walks the original text by `char` index while reading a
/// lower-cased copy, so the copy must keep the same chars at the same
/// positions: it is lowered with `to_ascii_lowercase()`, never `to_lowercase()`
/// (`İ` lowercases to two chars and shifts every later index; issue #328).
/// HTML tag and attribute names are ASCII-case-insensitive, so ASCII-only
/// folding is also what a browser does.
fn sanitize_html(html: &str) -> String {
    let mut result = html.to_string();

    // Strip tags with content: script, iframe, object, form, svg
    let strip_with_content = ["script", "iframe", "object", "form", "svg"];
    for tag in &strip_with_content {
        // Case-insensitive removal of <tag ...>...</tag> including self-closing variants
        let re_open_close = build_strip_regex_with_content(tag);
        result = re_open_close(&result);

        // Also strip self-closing variants like <svg/onload=...>
        result = strip_self_closing_tag(&result, tag);
    }

    // Strip self-closing / void tags: embed, base, meta
    let strip_self = ["embed", "base", "meta"];
    for tag in &strip_self {
        result = strip_tag_any_form(&result, tag);
    }

    // Strip on* event handler attributes
    result = strip_event_handlers(&result);

    // Neuter javascript: and data: URIs in remaining attributes
    result = neuter_dangerous_uris(&result);

    result
}

/// Remove `<tag ...>...</tag>` blocks (case-insensitive).
fn build_strip_regex_with_content(tag: &str) -> impl Fn(&str) -> String {
    let tag = tag.to_string();
    move |input: &str| {
        let mut result = String::new();
        let lower = input.to_ascii_lowercase();
        let open_pattern = format!("<{}", tag);
        let close_pattern = format!("</{}", tag);

        let mut i = 0;
        let chars: Vec<char> = input.chars().collect();
        let lower_chars: Vec<char> = lower.chars().collect();
        let len = chars.len();

        while i < len {
            // Check for opening tag
            if i + open_pattern.len() <= len {
                let slice: String = lower_chars[i..i + open_pattern.len()].iter().collect();
                if slice == open_pattern {
                    // Check that it's actually a tag (followed by space, >, /, or end)
                    let next_idx = i + open_pattern.len();
                    if next_idx >= len
                        || lower_chars[next_idx] == '>'
                        || lower_chars[next_idx] == '/'
                        || is_html_space(lower_chars[next_idx])
                    {
                        // Find closing tag
                        if let Some(close_start) =
                            find_pattern_ci(&lower_chars, next_idx, &close_pattern)
                        {
                            // Find the > after closing tag
                            let mut j = close_start + close_pattern.len();
                            while j < len && chars[j] != '>' {
                                j += 1;
                            }
                            i = if j < len { j + 1 } else { len };
                            continue;
                        } else {
                            // No closing tag — strip to end of opening tag
                            let mut j = next_idx;
                            while j < len && chars[j] != '>' {
                                j += 1;
                            }
                            i = if j < len { j + 1 } else { len };
                            continue;
                        }
                    }
                }
            }
            result.push(chars[i]);
            i += 1;
        }
        result
    }
}

fn find_pattern_ci(lower_chars: &[char], from: usize, pattern: &str) -> Option<usize> {
    let pat_chars: Vec<char> = pattern.chars().collect();
    let pat_len = pat_chars.len();
    let len = lower_chars.len();
    let mut i = from;
    while i + pat_len <= len {
        let mut matches = true;
        for (k, &pc) in pat_chars.iter().enumerate() {
            if lower_chars[i + k] != pc {
                matches = false;
                break;
            }
        }
        if matches {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Strip self-closing tag variants like `<tag/...>` or `<tag .../>`.
fn strip_self_closing_tag(input: &str, tag: &str) -> String {
    let mut result = String::new();
    let lower = input.to_ascii_lowercase();
    let lower_chars: Vec<char> = lower.chars().collect();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let pattern = format!("<{}", tag);
    let pat_len = pattern.len();

    let mut i = 0;
    while i < len {
        if i + pat_len <= len {
            let slice: String = lower_chars[i..i + pat_len].iter().collect();
            if slice == pattern {
                let next = i + pat_len;
                if next < len
                    && (lower_chars[next] == '/'
                        || lower_chars[next] == '>'
                        || is_html_space(lower_chars[next]))
                {
                    // Skip to closing >
                    let mut j = next;
                    while j < len && chars[j] != '>' {
                        j += 1;
                    }
                    i = if j < len { j + 1 } else { len };
                    continue;
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip any form of a tag (opening, closing, self-closing).
fn strip_tag_any_form(input: &str, tag: &str) -> String {
    let after_open = strip_self_closing_tag(input, tag);
    // Also strip closing tags
    let mut result = String::new();
    let lower = after_open.to_ascii_lowercase();
    let lower_chars: Vec<char> = lower.chars().collect();
    let chars: Vec<char> = after_open.chars().collect();
    let len = chars.len();
    let close_pattern = format!("</{}", tag);
    let pat_len = close_pattern.len();

    let mut i = 0;
    while i < len {
        if i + pat_len <= len {
            let slice: String = lower_chars[i..i + pat_len].iter().collect();
            if slice == close_pattern {
                let mut j = i + pat_len;
                while j < len && chars[j] != '>' {
                    j += 1;
                }
                i = if j < len { j + 1 } else { len };
                continue;
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// HTML whitespace (the chars that separate a tag name from its attributes).
fn is_html_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

/// What to do with one attribute found by [`rewrite_attributes`].
enum AttrEdit {
    Keep,
    Drop,
    /// Keep the attribute but replace its value with `#`.
    NeuterValue,
}

/// Walk every tag in `input` and rewrite its attributes.
///
/// This is a small tokenizer, not a substring search: text outside a tag is
/// copied untouched, and inside a tag a quoted value is consumed whole, so
/// `title="a only"` or `alt="x src=y"` are never mistaken for attributes.
/// `decide(name, value)` sees the ASCII-lower-cased attribute name and its
/// value (quotes removed) and returns the edit. Everything else is copied
/// from the original chars, so nothing is ever re-derived from a case-mapped
/// copy (issue #328).
fn rewrite_attributes(input: &str, decide: impl Fn(&str, Option<&str>) -> AttrEdit) -> String {
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut result = String::with_capacity(input.len());
    let mut i = 0;

    while i < len {
        let starts_tag = chars[i] == '<'
            && i + 1 < len
            && (chars[i + 1].is_ascii_alphabetic() || matches!(chars[i + 1], '/' | '!' | '?'));
        if !starts_tag {
            result.push(chars[i]);
            i += 1;
            continue;
        }

        // Tag name: copied as is.
        result.push('<');
        i += 1;
        while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '>') {
            result.push(chars[i]);
            i += 1;
        }

        // Attributes, until the closing `>`.
        while i < len {
            if is_html_space(chars[i]) || chars[i] == '/' {
                result.push(chars[i]);
                i += 1;
                continue;
            }
            if chars[i] == '>' {
                result.push('>');
                i += 1;
                break;
            }

            let attr_start = i;
            while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '=' | '>') {
                i += 1;
            }
            let name: String = chars[attr_start..i]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();
            // Optional `= value`, with whitespace allowed around the `=`.
            let mut k = i;
            while k < len && is_html_space(chars[k]) {
                k += 1;
            }
            let mut value: Option<(usize, usize, Option<char>, bool)> = None; // start, end, quote, closed
            let mut attr_end = i;
            if k < len && chars[k] == '=' {
                k += 1;
                while k < len && is_html_space(chars[k]) {
                    k += 1;
                }
                if k < len && (chars[k] == '"' || chars[k] == '\'') {
                    let quote = chars[k];
                    let start = k + 1;
                    let mut end = start;
                    while end < len && chars[end] != quote {
                        end += 1;
                    }
                    let closed = end < len;
                    value = Some((start, end, Some(quote), closed));
                    attr_end = if closed { end + 1 } else { end };
                } else {
                    let start = k;
                    let mut end = start;
                    while end < len && !is_html_space(chars[end]) && chars[end] != '>' {
                        end += 1;
                    }
                    value = Some((start, end, None, true));
                    attr_end = end;
                }
            }

            let value_text: Option<String> = value.map(|(s, e, _, _)| chars[s..e].iter().collect());
            if i == attr_start {
                // A stray `=` with no name: copy it so the scan always advances.
                result.push(chars[i]);
                i += 1;
                continue;
            }
            match decide(&name, value_text.as_deref()) {
                AttrEdit::Keep => result.extend(&chars[attr_start..attr_end]),
                AttrEdit::Drop => {
                    // Take the whitespace after a dropped attribute with it.
                    while attr_end < len && chars[attr_end] == ' ' {
                        attr_end += 1;
                    }
                }
                AttrEdit::NeuterValue => match value {
                    Some((vs, _, quote, closed)) => {
                        // Name, `=` and any whitespace around it, then the new value.
                        let lead_end = if quote.is_some() { vs - 1 } else { vs };
                        result.extend(&chars[attr_start..lead_end]);
                        match quote {
                            Some(q) => {
                                result.push(q);
                                result.push('#');
                                if closed {
                                    result.push(q);
                                }
                            }
                            None => result.push('#'),
                        }
                    }
                    None => result.extend(&chars[attr_start..attr_end]),
                },
            }
            i = attr_end;
        }
    }
    result
}

/// Remove on* event handler attributes from HTML tags.
fn strip_event_handlers(input: &str) -> String {
    rewrite_attributes(input, |name, _| {
        let b = name.as_bytes();
        if b.len() > 2 && b.starts_with(b"on") && b[2].is_ascii_alphabetic() {
            AttrEdit::Drop
        } else {
            AttrEdit::Keep
        }
    })
}

/// Replace javascript: and data: URIs in href/src attributes with #.
fn neuter_dangerous_uris(input: &str) -> String {
    rewrite_attributes(input, |name, value| {
        let Some(value) = value else {
            return AttrEdit::Keep;
        };
        if !(name.ends_with("href") || name.ends_with("src")) {
            return AttrEdit::Keep;
        }
        let lower = value.to_ascii_lowercase();
        let lower = lower.trim_start();
        if lower.starts_with("javascript:") || lower.starts_with("data:") {
            AttrEdit::NeuterValue
        } else {
            AttrEdit::Keep
        }
    })
}

#[cfg(test)]
mod tests {
    use crate::block::parse_blocks;
    use super::blocks_to_html;

    #[test]
    fn test_heading_rendering() {
        let blocks = parse_blocks("# Hello");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<h1>"));
        assert!(html.contains("Hello"));
    }

    #[test]
    fn test_bold_rendering() {
        let blocks = parse_blocks("**bold**");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn test_link_rendering() {
        let blocks = parse_blocks("[link](https://example.com)");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<a href=\"https://example.com\">link</a>"));
    }

    #[test]
    fn test_code_block_rendering() {
        let blocks = parse_blocks("```rust\nfn main() {}\n```");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<pre><code class=\"language-rust\">"));
    }

    #[test]
    fn test_strip_script_tags() {
        let blocks = parse_blocks("<script>alert(\"xss\")</script>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<script"));
        assert!(!html.contains("alert"));
    }

    #[test]
    fn test_strip_event_handlers() {
        let blocks = parse_blocks("<div onload=\"alert(1)\">test</div>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("onload"));
    }

    #[test]
    fn test_empty_input() {
        let blocks = parse_blocks("");
        let html = blocks_to_html(&blocks);
        assert!(html.trim().is_empty());
    }

    #[test]
    fn test_strip_svg_onload() {
        let blocks = parse_blocks("<svg/onload=alert(1)>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("onload"));
        assert!(!html.contains("<svg"));
    }

    #[test]
    fn test_neuter_javascript_uri() {
        let blocks = parse_blocks("<img src=\"javascript:alert(1)\">");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn test_strip_form() {
        let blocks = parse_blocks("<form action=\"https://evil.com\"><input></form>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<form"));
    }

    // Issue #328: the sanitizer scanned the original text by char index while
    // reading a `to_lowercase()` copy. `İ` (U+0130) lowercases to two chars, so
    // every later index drifted and a following tag slipped through.
    #[test]
    fn test_issue_328_dotted_capital_i_before_script() {
        let html = markdown_to_html_via_blocks("<div>\u{130}<script>alert(1)</script></div>");
        assert!(!html.to_lowercase().contains("<script"), "got: {html}");
        assert!(!html.contains("alert"), "got: {html}");
    }

    /// Every char whose lower/upper-case mapping changes its char count or UTF-8 length.
    fn case_shifting_chars() -> Vec<char> {
        (0..=0x10FFFFu32)
            .filter_map(char::from_u32)
            .filter(|c| {
                let lo: String = c.to_lowercase().collect();
                let up: String = c.to_uppercase().collect();
                let s = c.to_string();
                lo.chars().count() != 1
                    || up.chars().count() != 1
                    || lo.len() != s.len()
                    || up.len() != s.len()
            })
            .collect()
    }

    fn markdown_to_html_via_blocks(md: &str) -> String {
        blocks_to_html(&parse_blocks(md))
    }

    #[test]
    fn test_issue_328_case_shifting_chars_do_not_hide_dangerous_markup() {
        let chars = case_shifting_chars();
        // Sanity: the class contains the known offenders.
        for known in ['\u{130}', '\u{1E9E}', '\u{23A}', '\u{131}', '\u{212A}'] {
            assert!(chars.contains(&known), "missing {known:?}");
        }
        let payloads: [(&str, &[&str]); 4] = [
            ("<script>alert(1)</script>", &["<script", "alert(1)"]),
            (
                "<iframe src=\"https://evil.example\"></iframe>",
                &["<iframe", "evil.example"],
            ),
            (
                "<img src=\"x.png\" onerror=\"alert(1)\">",
                &["onerror", "alert(1)"],
            ),
            (
                "<a href=\"javascript:alert(1)\">x</a>",
                &["javascript:", "alert(1)"],
            ),
        ];
        let mut failures = Vec::new();
        for &c in &chars {
            for (payload, banned) in payloads {
                // One, three and many shifting chars before the payload, plus
                // the same chars inside the sanitizer input (not just a block start).
                let prefixes = [
                    c.to_string(),
                    c.to_string().repeat(3),
                    c.to_string().repeat(8),
                    c.to_string().repeat(40),
                ];
                for prefix in &prefixes {
                    let input = format!("{prefix}{payload}");
                    let out = super::sanitize_html(&input).to_lowercase();
                    if banned.iter().any(|b| out.contains(b)) {
                        failures.push(format!(
                            "U+{:04X} x{} {payload:?} -> {out:?}",
                            c as u32,
                            prefix.chars().count()
                        ));
                    }
                    // Whole pipeline: the chars sit inside a raw HTML block before the payload.
                    let md = format!("<div>{prefix}{payload}</div>");
                    let out = markdown_to_html_via_blocks(&md).to_lowercase();
                    if banned.iter().any(|b| out.contains(b)) {
                        failures.push(format!(
                            "pipeline U+{:04X} x{} {payload:?} -> {out:?}",
                            c as u32,
                            prefix.chars().count()
                        ));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} leaks, first 5:\n{}",
            failures.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    /// Run `check(prefix)` for every case-shifting char repeated 1, 4 and 8
    /// times (the counts the PR 493 review found offsets drifting at), and
    /// collect the failures it reports.
    fn for_each_shifting_prefix(what: &str, check: impl Fn(&str) -> Option<String>) {
        let mut failures = Vec::new();
        for c in case_shifting_chars() {
            for n in [1usize, 4, 8] {
                let p = c.to_string().repeat(n);
                if let Some(msg) = check(&p) {
                    failures.push(format!("U+{:04X} x{n}: {msg}", c as u32));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{what}: {} failures, first 5:\n{}",
            failures.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    /// `sanitize_html(input)` must equal `expected` exactly (no dropped or
    /// duplicated text, no mangled attribute).
    fn exact(input: &str, expected: &str) -> Option<String> {
        let out = super::sanitize_html(input);
        (out != expected).then(|| format!("{input:?} -> {out:?}, want {expected:?}"))
    }

    // Devin finding 1: an unquoted `src=`/`href=` value was emitted twice
    // (`src=src=map>`) once the scan reached it.
    #[test]
    fn test_issue_328_unquoted_and_quoted_uris_after_shifting_chars() {
        for_each_shifting_prefix("uri attributes", |p| {
            let cases = [
                // Safe values survive byte for byte, quoted or not.
                (
                    format!("<img alt=\"{p}\" src=map>"),
                    format!("<img alt=\"{p}\" src=map>"),
                ),
                (
                    format!("<img alt=\"{p}\" src=\"map\">"),
                    format!("<img alt=\"{p}\" src=\"map\">"),
                ),
                (
                    format!("<img alt='{p}' src='map'>"),
                    format!("<img alt='{p}' src='map'>"),
                ),
                (
                    format!("<a href=/x?{p}>{p}</a>"),
                    format!("<a href=/x?{p}>{p}</a>"),
                ),
                (
                    format!("{p}<a href=https://e.test/>{p}</a>{p}"),
                    format!("{p}<a href=https://e.test/>{p}</a>{p}"),
                ),
                // Dangerous values are neutered, in both value forms.
                (
                    format!("<img alt=\"{p}\" src=javascript:alert(1)>"),
                    format!("<img alt=\"{p}\" src=#>"),
                ),
                (
                    format!("<a href=\"JavaScript:alert(1)\">{p}</a>"),
                    format!("<a href=\"#\">{p}</a>"),
                ),
                (
                    format!("<a href='  data:text/html,x' title=\"{p}\">{p}</a>"),
                    format!("<a href='#' title=\"{p}\">{p}</a>"),
                ),
                (
                    format!("<img src=data:image/png;base64,AA alt=\"{p}\">"),
                    format!("<img src=# alt=\"{p}\">"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    // Devin finding 2: `strip_event_handlers` read text inside a quoted value
    // as an attribute name, so `title="... only"` lost `only` and its quote.
    #[test]
    fn test_issue_328_quoted_values_are_not_read_as_attribute_names() {
        for_each_shifting_prefix("event handlers", |p| {
            let cases = [
                (
                    format!("<p title=\"{p} only\">{p}</p>"),
                    format!("<p title=\"{p} only\">{p}</p>"),
                ),
                (
                    format!("<input value=\"{p} online\">"),
                    format!("<input value=\"{p} online\">"),
                ),
                (
                    format!("<img alt='{p} onerror=x' src=a>"),
                    format!("<img alt='{p} onerror=x' src=a>"),
                ),
                (
                    format!("<p class=\"{p} onfoo\" id=online>{p} onclick=x</p>"),
                    format!("<p class=\"{p} onfoo\" id=online>{p} onclick=x</p>"),
                ),
                // Real handlers are still removed, whatever precedes them.
                (
                    format!("<div title=\"{p} only\" onclick=\"x()\">{p}</div>"),
                    format!("<div title=\"{p} only\" >{p}</div>"),
                ),
                (
                    format!("<img src=x onerror=alert(1) alt=\"{p}\">"),
                    format!("<img src=x alt=\"{p}\">"),
                ),
                (
                    format!("<img alt=\"{p}\"/onerror=alert(1)>"),
                    format!("<img alt=\"{p}\"/>"),
                ),
                (
                    format!("<img alt=\"{p}\"\nonerror=alert(1)>"),
                    format!("<img alt=\"{p}\"\n>"),
                ),
                (
                    format!("{p} a < b onclick=x {p}"),
                    format!("{p} a < b onclick=x {p}"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    // Devin finding 3: no fixture put a void/self-closing tag after a
    // case-shifting char, so `strip_self_closing_tag` / `strip_tag_any_form`
    // could drift unnoticed.
    #[test]
    fn test_issue_328_void_tags_after_shifting_chars() {
        for_each_shifting_prefix("void tags", |p| {
            let cases = [
                // Stripped void tags leave exactly the surrounding text.
                (format!("{p}<base href=\"x\">{p}"), format!("{p}{p}")),
                (format!("{p}<BASE/>{p}"), format!("{p}{p}")),
                (
                    format!("{p}<meta\thttp-equiv=refresh content=\"0;url=x\">{p}"),
                    format!("{p}{p}"),
                ),
                (
                    format!("{p}<embed src=x/>{p}</embed>{p}"),
                    format!("{p}{p}{p}"),
                ),
                (format!("{p}<svg/onload=alert(1)>{p}"), format!("{p}{p}")),
                (format!("{p}<svg onload=alert(1)/>{p}"), format!("{p}{p}")),
                // Harmless void tags are kept untouched.
                (
                    format!("{p}<br>{p}<br/>{p}<br />{p}"),
                    format!("{p}<br>{p}<br/>{p}<br />{p}"),
                ),
                (
                    format!("{p}<img>{p}<img/>{p}<img src=\"a\"/>{p}"),
                    format!("{p}<img>{p}<img/>{p}<img src=\"a\"/>{p}"),
                ),
                (
                    format!("{p}<input>{p}<input value={p}/>{p}<input value=\"{p}\" disabled>"),
                    format!("{p}<input>{p}<input value={p}/>{p}<input value=\"{p}\" disabled>"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    #[test]
    fn test_strip_base() {
        let blocks = parse_blocks("<base href=\"https://evil.com\">");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<base"));
    }
}
