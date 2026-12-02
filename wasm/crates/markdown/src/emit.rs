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

/// Sanitize a URL: neuter javascript:, vbscript: and data: URIs.
///
/// `url` is a raw URL here (it is escaped by `escape_attr` afterwards, so a
/// literal `&#9;` stays text), hence no character-reference decoding.
fn sanitize_url(url: &str) -> String {
    if has_dangerous_scheme(url, false) {
        "#".to_string()
    } else {
        url.to_string()
    }
}

/// Decode the character reference that starts at `chars[i]` (which is `&`).
/// Returns the char and the index after the reference; a lone `&` that does
/// not start a reference is returned as is. Covers numeric references (decimal
/// and hex, with or without the `;`, any number of leading zeros) and the
/// named ones that can spell or hide a scheme. O(1) per call apart from the
/// digit run it consumes.
fn decode_char_ref(chars: &[char], i: usize) -> (char, usize) {
    let lone = ('&', i + 1);
    let at = |k: usize| chars.get(k).copied();
    if at(i + 1) == Some('#') {
        let (radix, mut k) = if matches!(at(i + 2), Some('x' | 'X')) {
            (16, i + 3)
        } else {
            (10, i + 2)
        };
        let digits_start = k;
        let mut value: u32 = 0;
        while let Some(d) = at(k).and_then(|c| c.to_digit(radix)) {
            value = value.saturating_mul(radix).saturating_add(d);
            k += 1;
        }
        if k == digits_start {
            return lone;
        }
        if at(k) == Some(';') {
            k += 1;
        }
        // NUL, surrogates and out-of-range values become U+FFFD.
        let c = char::from_u32(value)
            .filter(|&c| c != '\0')
            .unwrap_or('\u{FFFD}');
        return (c, k);
    }

    let mut k = i + 1;
    while k - i <= 9 && at(k).is_some_and(|c| c.is_ascii_alphanumeric()) {
        k += 1;
    }
    let name: String = chars[i + 1..k].iter().collect();
    if at(k) == Some(';') {
        let c = match name.as_str() {
            "Tab" => '\t',
            "NewLine" => '\n',
            "colon" => ':',
            "lpar" => '(',
            "rpar" => ')',
            "amp" | "AMP" => '&',
            _ => return lone,
        };
        return (c, k + 1);
    }
    // Legacy `&amp` without `;` (not when `=` follows, in an attribute).
    if matches!(name.as_str(), "amp" | "AMP") && at(k) != Some('=') {
        return ('&', k);
    }
    lone
}

/// Would a browser resolve `value` to a `javascript:`, `vbscript:` or `data:` URL?
///
/// Looks at the value the way the browser does before it reads the scheme:
/// character references decoded (only for an attribute value, `decode_refs`),
/// ASCII tab/LF/CR removed anywhere, leading C0 controls and U+0020 skipped
/// (WHATWG URL parsing: "remove any leading and trailing C0 control or space",
/// "remove all ASCII tab or newline"), then ASCII-lower-cased. Unicode
/// whitespace such as U+00A0 is *not* skipped: the scheme-start state needs an
/// ASCII letter first, so `\u{a0}data:x` has no scheme and is a relative path,
/// and treating it as `data:` would break a safe link. Only this decision uses
/// the normalised copy; the caller
/// keeps the original text when the value is benign. Reads just enough of the
/// value to see the longest scheme, so it is linear in the worst case.
fn has_dangerous_scheme(value: &str, decode_refs: bool) -> bool {
    const SCHEMES: [&str; 3] = ["javascript:", "vbscript:", "data:"];
    let chars: Vec<char> = value.chars().collect();
    let mut head = String::new();
    let mut i = 0;
    while i < chars.len() && head.len() < "javascript:".len() {
        let (c, next) = if decode_refs && chars[i] == '&' {
            decode_char_ref(&chars, i)
        } else {
            (chars[i], i + 1)
        };
        i = next;
        if matches!(c, '\t' | '\n' | '\r') {
            continue;
        }
        if head.is_empty() && c <= ' ' {
            continue;
        }
        head.push(c.to_ascii_lowercase());
    }
    SCHEMES.iter().any(|scheme| head.starts_with(scheme))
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
    sanitize_with_limit(html, MAX_SANITIZE_PASSES)
}

/// How many times [`sanitize_html`] re-runs its passes before giving up.
const MAX_SANITIZE_PASSES: usize = 8;

/// Run [`sanitize_pass`] until its output stops changing.
///
/// Removing something can join the text around it into new markup (a literal
/// `<` before a deleted `<!x>` and the letters `iframe`, a stripped element
/// between `<` and `script`), and that new markup was not there when the
/// forbidden elements were stripped. Sanitizing is only done when one more
/// pass changes nothing: then the output is, by construction, what the passes
/// accept. Each pass is linear, so the loop is bounded by `max_passes`; if the
/// text is still changing after that, it is not trusted and every `<` is
/// escaped, which makes whatever is left inert text.
fn sanitize_with_limit(html: &str, max_passes: usize) -> String {
    let mut current = html.to_string();
    for _ in 0..max_passes {
        let next = sanitize_pass(&current);
        if next == current {
            return current;
        }
        current = next;
    }
    current.replace('<', "&lt;")
}

/// Elements stripped together with their content: script, iframe, object,
/// form, svg, and the raw-text elements (style, xmp, noembed, noframes,
/// noscript, plaintext). Browsers do not decode entities in the raw-text ones,
/// so their `<` cannot be escaped safely; they go whole, like the others.
const STRIP_WITH_CONTENT: [&str; 11] = [
    "script",
    "iframe",
    "object",
    "form",
    "svg",
    "style",
    "xmp",
    "noembed",
    "noframes",
    "noscript",
    "plaintext",
];

/// Void / self-closing elements stripped in any form: embed, base, meta.
const STRIP_ANY_FORM: [&str; 3] = ["embed", "base", "meta"];

/// One round of stripping forbidden elements, event handlers and URI schemes.
///
/// Every stripper takes and returns the owned text and gives it back as is
/// when it holds nothing to strip, so a block with no forbidden element costs
/// a few byte scans per name, not a copy and a tokenizer walk each.
fn sanitize_pass(html: &str) -> String {
    let mut result = html.to_string();

    for tag in STRIP_WITH_CONTENT {
        // `<tag ...>...</tag>`, then the self-closing variants like `<svg/onload=...>`.
        result = strip_element_with_content(result, tag);
        result = strip_self_closing_tag(result, tag);
    }

    for tag in STRIP_ANY_FORM {
        result = strip_tag_any_form(result, tag);
    }

    // Strip on* event handler attributes
    result = strip_event_handlers(&result);

    // Neuter javascript: and data: URIs in remaining attributes
    result = neuter_dangerous_uris(&result);

    result
}

/// Can `bytes[at..]` be the end of a tag name: end of text, HTML whitespace,
/// `/` or `>`? (A name that goes on, as in `</stylesheet`, is another name.)
fn name_boundary_byte(bytes: &[u8], at: usize) -> bool {
    bytes
        .get(at)
        .is_none_or(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'/' | b'>'))
}

/// Does `input` hold `<name` (or `</name` when `closing`) as a whole tag name,
/// ASCII-case-insensitively? A byte scan with no allocation; it is a necessary
/// condition for the strippers below to match anything, so they skip text that
/// fails it. `name` is lower-case ASCII.
fn mentions_tag_ci(input: &str, name: &str, closing: bool) -> bool {
    let bytes = input.as_bytes();
    let name = name.as_bytes();
    let skip = if closing { 2 } else { 1 };
    for (lt, _) in input.match_indices('<') {
        let at = lt + skip;
        if closing && bytes.get(lt + 1) != Some(&b'/') {
            continue;
        }
        if bytes.len() >= at + name.len()
            && bytes[at..at + name.len()].eq_ignore_ascii_case(name)
            && name_boundary_byte(bytes, at + name.len())
        {
            return true;
        }
    }
    false
}

/// Does the whole tag name `name` (lower-case ASCII) start at `chars[at]`,
/// ignoring ASCII case? "Whole" means the next char ends a tag name
/// (see [`name_boundary_byte`]), so `<styles` is not `<style` and
/// `</stylesheet` does not close it. Compares in place, no allocation.
fn name_at(chars: &[char], at: usize, name: &str) -> bool {
    starts_with_ci(chars, at, name)
        && chars
            .get(at + name.len())
            .is_none_or(|&c| is_html_space(c) || matches!(c, '/' | '>'))
}

/// Index of the next `</name` at or after `from` that ends there (see
/// [`name_at`]), if any.
///
/// Only a `</` that `genuine` marks counts (see [`TagStarts`]): one inside a
/// comment, a quoted or unquoted attribute value, or the text of a raw-text
/// or text element is text to a browser, not the end of the element. `genuine`
/// also marks opening tags, so the `/` is checked here: `<xform>` is an opening
/// tag whose name ends in `form`, not a `</form>`.
fn find_closing_tag(chars: &[char], genuine: &[bool], from: usize, name: &str) -> Option<usize> {
    (from..chars.len())
        .find(|&j| genuine[j] && chars.get(j + 1) == Some(&'/') && name_at(chars, j + 2, name))
}

/// Remove `<tag ...>...</tag>` blocks (case-insensitive, whole tag names only).
fn strip_element_with_content(input: String, tag: &str) -> String {
    if !mentions_tag_ci(&input, tag, false) {
        return input;
    }
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let TagStarts {
        visible: real,
        genuine,
    } = real_tag_starts(&chars);
    let mut result = String::with_capacity(input.len());
    // Once a search finds no closer, none exists after any later opener
    // either; remember that instead of scanning to the end again each time.
    let mut no_closer_left = false;

    let mut i = 0;
    while i < len {
        // An opening tag, only where a browser reads one.
        if real[i] && name_at(&chars, i + 1, tag) {
            let next_idx = i + 1 + tag.len();
            // The content starts after the opening tag, so a `</tag` inside
            // its attribute values (`<form a=</form>`) is not a closer.
            let open_end = tag_end(&chars, next_idx);
            let found = if no_closer_left {
                None
            } else {
                find_closing_tag(&chars, &genuine, open_end, tag)
            };
            if found.is_none() {
                no_closer_left = true;
            }
            if let Some(close_start) = found {
                // Skip the rest of the closing tag
                i = tag_end(&chars, close_start + 2 + tag.len());
            } else {
                // No closing tag — strip to end of opening tag
                i = open_end;
            }
            continue;
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip self-closing tag variants like `<tag/...>` or `<tag .../>`.
fn strip_self_closing_tag(input: String, tag: &str) -> String {
    if !mentions_tag_ci(&input, tag, false) {
        return input;
    }
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let real = real_tag_starts(&chars).visible;
    let mut result = String::with_capacity(input.len());

    let mut i = 0;
    while i < len {
        if real[i] && i + 1 + tag.len() < len && name_at(&chars, i + 1, tag) {
            // Skip the whole tag; a `>` inside a quoted value does not end it.
            i = tag_end(&chars, i + 1 + tag.len());
            continue;
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip any form of a tag (opening, closing, self-closing).
fn strip_tag_any_form(input: String, tag: &str) -> String {
    let after_open = strip_self_closing_tag(input, tag);
    // Also strip closing tags
    if !mentions_tag_ci(&after_open, tag, true) {
        return after_open;
    }
    let chars: Vec<char> = after_open.chars().collect();
    let len = chars.len();
    let real = real_tag_starts(&chars).visible;
    let mut result = String::with_capacity(after_open.len());

    let mut i = 0;
    while i < len {
        if real[i] && chars.get(i + 1) == Some(&'/') && name_at(&chars, i + 2, tag) {
            i = tag_end(&chars, i + 2 + tag.len());
            continue;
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

/// The value of an attribute, as char indices into the scanned text.
struct AttrValue {
    /// First char of the value (after the opening quote, if any).
    start: usize,
    /// One past the last char of the value (the closing quote, if any, is at `end`).
    end: usize,
    quote: Option<char>,
    /// A quoted value that reached the end of the text without its closing quote.
    closed: bool,
}

/// One attribute of a tag: `start..name_end` is the name, `end` is one past
/// the whole attribute (name, `=`, spacing and value).
struct Attr {
    start: usize,
    name_end: usize,
    end: usize,
    value: Option<AttrValue>,
}

/// Scan the body of a start or end tag, from `i` (just after the tag name) to
/// the `>` that closes it. Returns the attributes, the index one past the `>`
/// (or `chars.len()` if the tag never closes) and whether it closed.
///
/// This follows the HTML tokenizer's attribute states, which is what the
/// browser that later parses our output does, so the two never disagree about
/// where a tag ends: a quote only opens a value right after `=`, a quoted
/// value runs to its matching quote (a `>` inside it does not end the tag),
/// and the first char of a name is always part of the name (so `=` can be
/// one). Every loop turn consumes at least one char, so the scan is linear.
fn scan_tag(chars: &[char], mut i: usize) -> (Vec<Attr>, usize, bool) {
    let len = chars.len();
    let mut attrs = Vec::new();
    while i < len {
        if is_html_space(chars[i]) || chars[i] == '/' {
            i += 1;
            continue;
        }
        if chars[i] == '>' {
            return (attrs, i + 1, true);
        }

        let start = i;
        i += 1; // the first char is part of the name even if it is `=`
        while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '=' | '>') {
            i += 1;
        }
        let name_end = i;

        // Optional `= value`, with whitespace allowed around the `=`.
        let mut k = i;
        while k < len && is_html_space(chars[k]) {
            k += 1;
        }
        let mut end = name_end;
        let mut value = None;
        if k < len && chars[k] == '=' {
            k += 1;
            while k < len && is_html_space(chars[k]) {
                k += 1;
            }
            if k < len && matches!(chars[k], '"' | '\'') {
                let quote = chars[k];
                let vstart = k + 1;
                let mut vend = vstart;
                while vend < len && chars[vend] != quote {
                    vend += 1;
                }
                let closed = vend < len;
                end = if closed { vend + 1 } else { vend };
                value = Some(AttrValue {
                    start: vstart,
                    end: vend,
                    quote: Some(quote),
                    closed,
                });
            } else {
                let mut vend = k;
                while vend < len && !is_html_space(chars[vend]) && chars[vend] != '>' {
                    vend += 1;
                }
                end = vend;
                value = Some(AttrValue {
                    start: k,
                    end: vend,
                    quote: None,
                    closed: true,
                });
            }
        }
        attrs.push(Attr {
            start,
            name_end,
            end,
            value,
        });
        i = end;
    }
    (attrs, len, false)
}

/// Index one past the `>` that closes the tag whose name ends at `i`.
fn tag_end(chars: &[char], i: usize) -> usize {
    scan_tag(chars, i).1
}

/// Elements whose content is text with character references decoded
/// (RCDATA). Their content is escaped, not removed: writing `<` as `&lt;`
/// shows the same text there. The raw-text elements (style, xmp, noembed,
/// noframes, noscript, plaintext) do not decode references, so they are
/// stripped with their content instead (see [`sanitize_pass`]).
const TEXT_ELEMENTS: [&str; 2] = ["textarea", "title"];

/// Does `chars[at..]` start with `pattern` (lower-case ASCII), ignoring ASCII case?
fn starts_with_ci(chars: &[char], at: usize, pattern: &str) -> bool {
    let mut k = at;
    for p in pattern.chars() {
        if k >= chars.len() || chars[k].to_ascii_lowercase() != p {
            return false;
        }
        k += 1;
    }
    true
}

/// One past the end of the comment that starts with `<!--` at `i`, or `None`
/// if it never closes. Per the HTML tokenizer a comment ends at `-->` or
/// `--!>`, and `<!-->` / `<!--->` are complete comments.
fn comment_end(chars: &[char], i: usize) -> Option<usize> {
    let start = i + 4;
    if start < chars.len() && chars[start] == '>' {
        return Some(start + 1);
    }
    if start + 1 < chars.len() && chars[start] == '-' && chars[start + 1] == '>' {
        return Some(start + 2);
    }
    let mut j = start;
    while j + 2 < chars.len() {
        if chars[j] == '-' && chars[j + 1] == '-' {
            if chars[j + 2] == '>' {
                return Some(j + 3);
            }
            if chars[j + 2] == '!' && j + 3 < chars.len() && chars[j + 3] == '>' {
                return Some(j + 4);
            }
        }
        j += 1;
    }
    None
}

/// Elements whose content a browser reads as raw text up to the matching
/// close tag (no markup, no references). `plaintext` has no close tag.
const RAW_TEXT_ELEMENTS: [&str; 8] = [
    "script",
    "iframe",
    "style",
    "xmp",
    "noembed",
    "noframes",
    "noscript",
    "plaintext",
];

/// Index of the `</name` that ends the text-element content starting at
/// `from` (a close tag needs a space, `/` or `>` after the name), or `chars.len()`.
fn find_closer(chars: &[char], from: usize, name: &str) -> usize {
    let closer = format!("</{name}");
    let mut j = from;
    while j < chars.len() {
        if chars[j] == '<'
            && starts_with_ci(chars, j, &closer)
            && j + closer.len() < chars.len()
            && (is_html_space(chars[j + closer.len()])
                || matches!(chars[j + closer.len()], '/' | '>'))
        {
            return j;
        }
        j += 1;
    }
    chars.len()
}

/// Where tags start in a text, in two strengths (see [`real_tag_starts`]).
struct TagStarts {
    /// `<` that the strippers must see: real tag starts, plus a `<` inside a
    /// tag name or among attribute names or unquoted values, which is not
    /// markup to a browser but may join into a tag once its surroundings go.
    visible: Vec<bool>,
    /// Only the `<` a browser reads as the start of a tag. A `</name` here is
    /// a real end tag, so it can close a stripped element.
    genuine: Vec<bool>,
}

/// Which `<` in `chars` start a real tag, as a browser tokenizes the text?
///
/// The strippers look for `<script`, `<base` and the like by substring, but
/// that text is only markup where a browser would read markup: not inside a
/// quoted attribute value (`<p title="<base href='">`), a comment, or the
/// content of a raw-text or text element. Matching it there changes (or, with
/// an unmatched quote, truncates) markup that was safe. This walk follows the
/// same rules as [`rewrite_attributes`] (tags through [`scan_tag`], comments,
/// bogus `<!`/`<?`/`</ ` constructs up to their first `>`) and, like a
/// browser, treats the content of raw-text and text elements as text up to
/// the close tag (when there is none, the strippers drop only the open tag and
/// the content becomes markup, so it is walked as markup). The walk stops at a tag that never closes (the rest is
/// inside it, and a browser drops it). Linear: every step moves forward.
fn real_tag_starts(chars: &[char]) -> TagStarts {
    let len = chars.len();
    let mut starts = vec![false; len];
    let mut genuine = vec![false; len];
    let mut no_closer: Vec<String> = Vec::new();
    let mut i = 0;
    while i < len {
        if chars[i] != '<' || i + 1 >= len {
            i += 1;
            continue;
        }
        let next = chars[i + 1];
        let is_end_tag = next == '/' && i + 2 < len && chars[i + 2].is_ascii_alphabetic();
        if !(next.is_ascii_alphabetic() || is_end_tag) {
            if next == '!' && i + 3 < len && chars[i + 2] == '-' && chars[i + 3] == '-' {
                i = comment_end(chars, i).unwrap_or(len);
            } else if matches!(next, '!' | '?' | '/') {
                i += 2;
                while i < len && chars[i] != '>' {
                    i += 1;
                }
                i = (i + 1).min(len);
            } else {
                i += 1;
            }
            continue;
        }
        starts[i] = true;
        genuine[i] = true;
        let name_start = i + if is_end_tag { 2 } else { 1 };
        let mut name_end = name_start;
        while name_end < len
            && !is_html_space(chars[name_end])
            && !matches!(chars[name_end], '/' | '>')
        {
            name_end += 1;
        }
        let name: String = chars[name_start..name_end]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();
        let (attrs, end, closed) = scan_tag(chars, name_end);
        if !closed {
            break;
        }
        // A `<` in the tag name or among the attribute names is not markup to
        // a browser either, but stripping it removes text that would join into
        // a tag once its surroundings go (`<scr<script>q</script>ipt ...>`),
        // so those stay visible to the strippers. Only quoted values are
        // hidden: text there stays text, whatever is removed around it.
        for (k, c) in chars.iter().enumerate().take(end).skip(name_start) {
            if *c == '<' {
                starts[k] = true;
            }
        }
        for attr in &attrs {
            if let Some(v) = &attr.value
                && v.quote.is_some()
            {
                starts[v.start..v.end].fill(false);
            }
        }
        i = end;
        if !is_end_tag
            && (RAW_TEXT_ELEMENTS.contains(&name.as_str())
                || TEXT_ELEMENTS.contains(&name.as_str()))
            && !no_closer.contains(&name)
        {
            let stop = find_closer(chars, i, &name);
            if stop == len {
                // No close tag: the strippers drop just this open tag, and
                // what follows becomes markup, so keep walking it as markup
                // (over-marking only strips more). Later ones have no closer
                // either; do not search to the end again for each.
                no_closer.push(name);
            } else {
                i = stop;
            }
        }
    }
    TagStarts {
        visible: starts,
        genuine,
    }
}

/// Walk every tag in `input` and rewrite its attributes.
///
/// This is a small HTML tokenizer, not a substring search, and it is built so
/// that nothing it reads can be hidden from it by what came before:
///
/// * Text is copied untouched. `<` + letter, or `</` + letter, opens a tag
///   whose attributes go through [`scan_tag`]; `decide(name, value)` sees the
///   ASCII-lower-cased attribute name and its value (quotes removed) and
///   returns the edit. A tag that never closes is dropped (a browser drops it
///   at the end of the input too), so a half-open quote cannot carry over into
///   whatever is concatenated after this fragment.
/// * Quote state only exists inside a tag. A real comment (`<!-- ... -->`) is
///   copied verbatim and ends where the HTML tokenizer ends it; an unclosed
///   one is dropped. The other constructs that start with `<` and are not
///   tags (`<!DOCTYPE>`, `<![CDATA[`, `<?...?>`, `</ ...>`) are deleted up to
///   their first `>`. They are never kept, so their end cannot differ between
///   us and a browser (CDATA, for one, ends at `]]>` only inside `<math>`).
/// * The content of `<textarea>` and `<title>` is text to an HTML parser but
///   live markup inside `<math>`, which is decided by tree-building state we
///   do not have. Its `<` is written as `&lt;` up to the close tag, so it is
///   inert either way (and a literal `<img src="data:...">` typed into a
///   `<textarea>` shows as typed: those elements decode references). The
///   raw-text elements (`<style>`, `<xmp>`, ...) do not, so [`sanitize_pass`]
///   removes them with their content before this runs.
///
/// Everything is copied from the original chars, never re-derived from a
/// case-mapped copy (issue #328).
fn rewrite_attributes(input: &str, decide: impl Fn(&str, Option<&str>) -> AttrEdit) -> String {
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut result = String::with_capacity(input.len());
    let mut i = 0;

    while i < len {
        if chars[i] != '<' || i + 1 >= len {
            result.push(chars[i]);
            i += 1;
            continue;
        }

        let next = chars[i + 1];
        let is_end_tag = next == '/' && i + 2 < len && chars[i + 2].is_ascii_alphabetic();
        if !(next.is_ascii_alphabetic() || is_end_tag) {
            if next == '!' && i + 3 < len && chars[i + 2] == '-' && chars[i + 3] == '-' {
                // Comment: verbatim, or gone if it never closes.
                if let Some(end) = comment_end(&chars, i) {
                    result.extend(&chars[i..end]);
                    i = end;
                } else {
                    i = len;
                }
            } else if matches!(next, '!' | '?' | '/') {
                // Doctype, CDATA, processing instruction, bogus comment,
                // `</ x>`: deleted through the first `>`. A literal `<` just
                // before it would be joined to what follows into a new tag,
                // so it is written as text instead.
                if result.ends_with('<') {
                    result.pop();
                    result.push_str("&lt;");
                }
                i += 2;
                while i < len && chars[i] != '>' {
                    i += 1;
                }
                i = (i + 1).min(len);
            } else {
                result.push('<');
                i += 1;
            }
            continue;
        }

        // Tag name: copied as is.
        let name_start = i;
        i += if is_end_tag { 2 } else { 1 };
        let tag_name_start = i;
        while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '>') {
            i += 1;
        }
        let tag_name: String = chars[tag_name_start..i]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();

        let (attrs, end, closed) = scan_tag(&chars, i);
        if !closed {
            break;
        }
        result.extend(&chars[name_start..i]);
        let mut cursor = i;
        for attr in &attrs {
            result.extend(&chars[cursor..attr.start]);
            let name: String = chars[attr.start..attr.name_end]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();
            let value_text: Option<String> = attr
                .value
                .as_ref()
                .map(|v| chars[v.start..v.end].iter().collect());
            cursor = attr.end;
            match decide(&name, value_text.as_deref()) {
                AttrEdit::Keep => result.extend(&chars[attr.start..attr.end]),
                AttrEdit::Drop => {
                    // Take the whitespace after a dropped attribute with it.
                    while cursor < len && chars[cursor] == ' ' {
                        cursor += 1;
                    }
                }
                AttrEdit::NeuterValue => match &attr.value {
                    Some(v) => {
                        // Name, `=` and any whitespace around it, then the new value.
                        let lead_end = if v.quote.is_some() {
                            v.start - 1
                        } else {
                            v.start
                        };
                        result.extend(&chars[attr.start..lead_end]);
                        match v.quote {
                            Some(q) => {
                                result.push(q);
                                result.push('#');
                                if v.closed {
                                    result.push(q);
                                }
                            }
                            None => result.push('#'),
                        }
                    }
                    None => result.extend(&chars[attr.start..attr.end]),
                },
            }
        }
        result.extend(&chars[cursor..end]);
        i = end;

        // A text element's content, up to its close tag, as inert text.
        if !is_end_tag && TEXT_ELEMENTS.contains(&tag_name.as_str()) {
            let stop = find_closer(&chars, i, &tag_name);
            for &c in &chars[i..stop] {
                if c == '<' {
                    result.push_str("&lt;");
                } else {
                    result.push(c);
                }
            }
            i = stop;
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

/// Replace javascript:, vbscript: and data: URIs in href/src attributes with #,
/// however the scheme is spelled (see [`has_dangerous_scheme`]).
fn neuter_dangerous_uris(input: &str) -> String {
    rewrite_attributes(input, |name, value| {
        let Some(value) = value else {
            return AttrEdit::Keep;
        };
        // Exact names: `data-src` or `srcset` are not URL attributes.
        if !matches!(name, "href" | "src" | "xlink:href") {
            return AttrEdit::Keep;
        }
        if has_dangerous_scheme(value, true) {
            AttrEdit::NeuterValue
        } else {
            AttrEdit::Keep
        }
    })
}

#[cfg(test)]
mod tests {
    use super::blocks_to_html;
    use crate::block::parse_blocks;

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

    // Devin finding (security, fail-open): a comment containing a quote left
    // the scanner inside a quoted value, so attributes on every later element
    // went unsanitized. No construct before an element may change what is
    // done to it.
    #[test]
    fn test_issue_328_no_construct_hides_a_following_element() {
        let prefixes = [
            // Comments, with every quote shape and odd terminators.
            "<!-- \" -->",
            "<!-- ' -->",
            "<!--\" -->",
            "<!--\"-->",
            "<!-- \"",
            "<!-->",
            "<!--->",
            "<!-- -- > \" -->",
            "<!-- > ' -->",
            "<!-- <a title=\" -->",
            "<!-- <a title=\" --><!-- \" -->",
            "<!--x--!>\"",
            // Unbalanced quotes in text.
            "\"",
            "'",
            "a \" b ' c",
            "x = \"1",
            "<",
            "<<\"",
            "< \"",
            // CDATA, processing instructions, doctypes, bogus comments.
            "<![CDATA[ \" ]]>",
            "<![CDATA[ ' > ]]>",
            "<?php \" ?>",
            "<? ' >",
            "<?xml version=\"1.0 ?>",
            "<!x \">",
            "<!DOCTYPE html \"x>",
            "<!DOCTYPE \"a>",
            "<!>\"",
            "<!\">",
            // End tags and malformed end tags.
            "</x \">",
            "</x '>",
            "</ \">",
            "</\">",
            "</>\"",
            "</x a=b \">",
            // Tags whose quotes are balanced.
            "<a title=\"x\">",
            "<p title='\">'>",
            "<p title=\">\">\"",
            // Raw-text elements: the browser ends them at their close tag,
            // whatever `<!--` they hold.
            "<style><!--</style>",
            "<style>\"</style>",
            "<textarea><!--</textarea>",
            "<title><!--</title>",
            "<xmp><!--</xmp>",
            "<noscript><!--</noscript>",
            "<math><style><!--</style>",
        ];
        let payload = "<img src=x onerror=alert(1)>\
                       <a href=\"javascript:alert(1)\">x</a>\
                       <a href='JaVaScRiPt:alert(1)'>x</a>\
                       <img src=data:text/html,x onload=alert(2)>\
                       <img src=\"data:text/html,x\" ONCLICK = \"alert(3)\">";
        let mut failures = Vec::new();
        for prefix in prefixes {
            for (label, input) in [
                ("bare", format!("{prefix}{payload}")),
                ("nested", format!("<div>{prefix}{payload}</div>")),
                ("repeated", format!("{prefix}{prefix}{payload}")),
                ("suffix", format!("{prefix}{payload}{prefix}{payload}")),
            ] {
                // Only a `<div>` makes the input an HTML block; anything else
                // is a paragraph, where the markup is escaped text.
                let mut outs = vec![("sanitize", super::sanitize_html(&input))];
                if label == "nested" {
                    outs.push(("pipeline", markdown_to_html_via_blocks(&input)));
                }
                for (stage, out) in outs {
                    let lower = out.to_ascii_lowercase();
                    if ["onerror", "onload", "onclick", "javascript:", "data:"]
                        .iter()
                        .any(|b| lower.contains(b))
                    {
                        failures.push(format!("{stage}/{label} {prefix:?} -> {out:?}"));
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

    // A construct before an element must not disturb it: comments stay,
    // the other non-tag constructs are deleted, and a following benign
    // element is left byte for byte.
    #[test]
    fn test_issue_328_constructs_do_not_disturb_following_markup() {
        let after = "<p title=\"a only\" class=b>t</p>";
        for comment in ["<!-- \" -->", "<!-->", "<!--->", "<!---->", "<!-- a --!>"] {
            assert_eq!(
                super::sanitize_html(&format!("{comment}{after}")),
                format!("{comment}{after}")
            );
        }
        for gone in [
            "<![CDATA[ ' ]]>",
            "<?x \" ?>",
            "<!x \">",
            "</x \">",
            "<!DOCTYPE html>",
            "</>",
            "</ x>",
        ] {
            let out = super::sanitize_html(&format!("{gone}{after}"));
            assert!(out.ends_with(after), "{gone:?} -> {out:?}");
            assert!(
                !out.contains("<!") && !out.contains("<?"),
                "{gone:?} -> {out:?}"
            );
        }
        // An unclosed comment or tag is dropped, never carried into what
        // is concatenated after this fragment.
        assert_eq!(super::sanitize_html("a<!-- \" b"), "a");
        assert_eq!(super::sanitize_html("a<b title=\"x"), "a");
        assert_eq!(super::sanitize_html("a<b title=x"), "a");
        assert_eq!(super::sanitize_html("a</b title=\"x"), "a");
    }

    // Raw-text elements are removed with their content, so a quote or `<!--`
    // opened inside one cannot hide a tag after it; RCDATA elements keep their
    // text with `<` escaped (read as markup by `<math>`, inert either way).
    #[test]
    fn test_issue_328_text_elements_cannot_hide_a_following_tag() {
        let cases = [
            (
                "<style><a title=\"</style><img src=x onerror=alert(1)> \"></style>",
                "<img src=x > \"></style>",
            ),
            (
                "<math><style><a t=\" </style> \" onerror=alert(1)>",
                "<math> \" onerror=alert(1)>",
            ),
            (
                "<style><!--</style><img src=x onerror=alert(1)>-->",
                "<img src=x >-->",
            ),
            (
                "<TEXTAREA><img src = \"data:x\"></TeXtArEa >",
                "<TEXTAREA>&lt;img src = \"data:x\"></TeXtArEa >",
            ),
            (
                "<title></titlex><b onclick=x></title/><b onclick=x>",
                "<title>&lt;/titlex>&lt;b onclick=x></title/><b >",
            ),
            ("<xmp><i onclick=x></xmp>", ""),
            // No closer: only the open tag goes, the rest is ordinary markup.
            ("<xmp><i onclick=x>", "<i >"),
        ];
        for (input, want) in cases {
            assert_eq!(super::sanitize_html(input), want, "{input:?}");
        }
        // The text of a textarea reads back exactly as typed.
        assert_eq!(
            super::sanitize_html("<textarea><img src = \"data:x\"></textarea>"),
            "<textarea>&lt;img src = \"data:x\"></textarea>"
        );
    }

    const FORBIDDEN_ELEMENTS: [&str; 14] = [
        "script",
        "iframe",
        "object",
        "form",
        "svg",
        "style",
        "xmp",
        "noembed",
        "noframes",
        "noscript",
        "plaintext",
        "embed",
        "base",
        "meta",
    ];

    /// Why `out` is not safe to hand to a browser, if it is not: a forbidden
    /// element opener, or an event handler / dangerous scheme inside a tag.
    fn unsafe_reason(out: &str) -> Option<String> {
        let lower = out.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        for (at, _) in lower.match_indices('<') {
            let rest = &lower[at + 1..];
            for name in FORBIDDEN_ELEMENTS {
                if let Some(after) = rest.strip_prefix(name) {
                    let delim = after.bytes().next();
                    if delim.is_none_or(|b| b == b'>' || b == b'/' || b.is_ascii_whitespace()) {
                        return Some(format!("forbidden element <{name}"));
                    }
                }
            }
            if bytes.get(at + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
                let tag = rest.split('>').next().unwrap_or(rest);
                for bad in ["onerror", "onload", "onclick", "javascript:", "data:"] {
                    if tag.contains(bad) {
                        return Some(format!("tag carries {bad}"));
                    }
                }
            }
        }
        None
    }

    // Devin finding (security, fail-open): removing a declaration (or a
    // forbidden element) can join the text around it into a new tag, e.g.
    // `<<!x>iframe ...>`. Whatever a pass removes, nothing forbidden may be
    // left once sanitizing is done.
    #[test]
    fn test_issue_328_removals_never_form_a_forbidden_tag() {
        let constructs = [
            "<!x>",
            "<!>",
            "<!DOCTYPE html>",
            "<![CDATA[x]]>",
            "<?x>",
            "<?x?>",
            "</ x>",
            "</>",
            "<!x \">",
            "<!-- unclosed",
            "<script>q</script>",
            "<svg>q</svg>",
            "<form>q</form>",
            "<style>q</style>",
            "<xmp>q</xmp>",
            "<noscript>q</noscript>",
            "<embed>",
            "<meta>",
            "<base>",
            "<iframe>q</iframe>",
            "<object>q</object>",
            "<plaintext>q</plaintext>",
        ];
        let mut inputs: Vec<String> = Vec::new();
        for name in FORBIDDEN_ELEMENTS {
            let tail = format!(" src=\"javascript:alert(1)\" onerror=alert(1)>x</{name}>");
            for c in constructs {
                inputs.push(format!("<{c}{name}{tail}"));
                inputs.push(format!("<{c}{c}{name}{tail}"));
                inputs.push(format!("<<{c}{name}{tail}"));
                inputs.push(format!("<<<{c}{c}{name}{tail}"));
                inputs.push(format!("<<{c}<{c}{name}{tail}"));
                let (a, b) = name.split_at(name.len() / 2);
                inputs.push(format!("<{a}{c}{b}{tail}"));
                inputs.push(format!("<{c}<{a}{c}{b}{tail}"));
                inputs.push(format!("</{c}{name}{tail}"));
            }
        }
        // The literal shapes from the review.
        for s in [
            "<<!x>iframe src=\"javascript:alert(1)\" onerror=alert(1)>",
            "<ifr<!x>ame onerror=alert(1)>",
            "<<!x>script>alert(1)</script>",
            "<<?x>iframe onerror=alert(1)>",
            "<<<!x>!x>iframe onerror=alert(1)>",
            "<</ x>iframe onerror=alert(1)>",
            "<<script>q</script>iframe onerror=alert(1)>",
            "<<svg>q</svg>iframe onerror=alert(1)>",
        ] {
            inputs.push(s.to_string());
        }
        let mut failures = Vec::new();
        for input in &inputs {
            let direct = super::sanitize_html(input);
            let piped = markdown_to_html_via_blocks(&format!("<div>{input}</div>"));
            for (stage, out) in [("sanitize", direct.clone()), ("pipeline", piped)] {
                if let Some(why) = unsafe_reason(&out) {
                    failures.push(format!("{stage}: {why}: {input:?} -> {out:?}"));
                }
            }
            // Settled: sanitizing its own output changes nothing.
            if super::sanitize_html(&direct) != direct {
                failures.push(format!("not a fixed point: {input:?} -> {direct:?}"));
            }
        }
        assert!(
            failures.is_empty(),
            "{} failures of {} inputs, first 5:\n{}",
            failures.len(),
            inputs.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    // Input that keeps changing under repeated sanitizing is made inert, not
    // returned half-processed: with a budget of one pass the nested element
    // below is still revealing a new tag, so every `<` is escaped.
    #[test]
    fn test_issue_328_unsettled_output_is_escaped() {
        let input = "<<svg>q</svg>iframe src=x onerror=alert(1)>";
        let out = super::sanitize_with_limit(input, 1);
        assert!(!out.contains('<'), "{out:?}");
        // With the real budget it settles and the element is gone.
        let out = super::sanitize_html(input);
        assert!(unsafe_reason(&out).is_none(), "{out:?}");
        // Deep nesting terminates and stays safe.
        let mut deep = String::from("<iframe onerror=alert(1)>");
        for _ in 0..200 {
            deep = format!("<<!x>{deep}");
        }
        let out = super::sanitize_html(&deep);
        assert!(unsafe_reason(&out).is_none(), "{out:?}");
        // Benign input settles on the first pass: nothing is escaped.
        let benign = "<p class=\"a\">1 &lt; 2 <b>x</b><!-- c --></p>";
        assert_eq!(super::sanitize_html(benign), benign);
    }

    // Devin finding: with no closer anywhere, every opener searched to the
    // end of the text (quadratic).
    #[test]
    fn test_issue_328_missing_closers_are_linear() {
        let n = 50_000;
        let mut inputs = Vec::new();
        for name in ["script", "form", "style"] {
            for sep in [" ", "\x0c", "\r"] {
                inputs.push(format!("<{name}{sep}>").repeat(n));
            }
            inputs.push(format!("<{name} x=\"y\">").repeat(n));
            inputs.push(format!("<{name}>").repeat(n));
        }
        let start = std::time::Instant::now();
        for input in &inputs {
            let out = super::sanitize_html(input);
            assert!(unsafe_reason(&out).is_none());
        }
        let took = start.elapsed();
        assert!(took.as_secs() < 20, "took {took:?}");
    }

    // Devin finding: browsers do not decode entities in raw-text elements,
    // so escaping their `<` corrupts CSS and displayed text. These elements
    // are dropped whole instead; the RCDATA ones (textarea, title) decode
    // entities, so escaping stays invisible there.
    #[test]
    fn test_issue_328_raw_text_elements_are_removed_with_content() {
        for name in [
            "style",
            "xmp",
            "noembed",
            "noframes",
            "noscript",
            "plaintext",
        ] {
            for (input, want) in [
                (format!("a<{name}>x < y</{name}>b"), "ab"),
                (format!("a<{}>x < y</{}>b", name.to_uppercase(), name), "ab"),
                (format!("a<{name} id=1>q</{name} >b"), "ab"),
                (format!("a<{name}/>b"), "ab"),
            ] {
                assert_eq!(super::sanitize_html(&input), want, "{input:?}");
            }
        }
        // `<` in CSS is gone with the element, not turned into `&lt;`.
        let out = super::sanitize_html("<p>x</p><style>a[b=\"<\"]{c:d}</style><p>y</p>");
        assert_eq!(out, "<p>x</p><p>y</p>");
        // RCDATA elements stay, with their `<` escaped (decoded on display).
        assert_eq!(
            super::sanitize_html("<textarea>1 < 2</textarea><title>a<b</title>"),
            "<textarea>1 &lt; 2</textarea><title>a&lt;b</title>"
        );
    }

    // Devin finding: a closer the browser does not read as markup (inside a
    // comment, a quoted attribute value, a text element, a raw-text child, or
    // an unquoted attribute value) was taken as the end of a stripped element,
    // so the content after it was left behind.
    #[test]
    fn test_issue_328_fake_closers_do_not_end_stripped_elements() {
        // Elements whose content is markup: a fake closer can hide anywhere in it.
        for name in ["form", "object", "svg"] {
            let fakes = [
                format!("<!-- </{name}> -->"),
                format!("<!-- <script>x</{name}>y</script> -->"),
                format!("<!--x--!></{name}-->"),
                format!("<i title=\"</{name}>\">k</i>"),
                format!("<i title='</{name}>'>k</i>"),
                format!("<i a=</{name}>>k</i>"),
                format!("<textarea></{name}></textarea>"),
                format!("<title></{name}></title>"),
                format!("<TEXTAREA></{}></TEXTAREA>", name.to_uppercase()),
            ];
            for fake in &fakes {
                for opener in [
                    format!("<{name}>"),
                    format!("<{name} data-x=\"</{name}>\">"),
                    format!("<{name} data-x='</{name}>'>"),
                    format!("<{name} data-x=</{name}>>"),
                ] {
                    let input = format!("a{opener}{fake}LEAK<b>LEAK</b></{name}>c");
                    assert_eq!(super::sanitize_html(&input), "ac", "{input:?}");
                    let input = format!("a{opener}x{fake}LEAK</{name} >c<p>ok</p>");
                    assert_eq!(super::sanitize_html(&input), "ac<p>ok</p>", "{input:?}");
                }
            }
        }
        // Raw-text children of a form/object hold their closers as text.
        for name in ["form", "object"] {
            for child in ["style", "xmp", "noembed", "noframes", "noscript"] {
                let input = format!("a<{name}><{child}></{name}>LEAK</{child}>LEAK</{name}>c");
                assert_eq!(super::sanitize_html(&input), "ac", "{input:?}");
            }
        }
        // Raw-text elements end at their own closer, not at another one.
        for name in [
            "script", "iframe", "style", "xmp", "noembed", "noframes", "noscript",
        ] {
            let input = format!("a<{name}></p></form></svg>LEAK</{name}>c");
            assert_eq!(super::sanitize_html(&input), "ac", "{input:?}");
        }
        // A real closer after a fake one still ends the element, and nothing
        // past it is touched.
        assert_eq!(
            super::sanitize_html(
                "<form><!-- </form> -->x</form><p>keep &amp; <!-- </form> --></p>"
            ),
            "<p>keep &amp; <!-- </form> --></p>"
        );
    }

    // Devin finding: `find_closing_tag` took any genuine tag start followed by
    // the name two chars later as the closer, so `<xform>` (an opening tag
    // that merely ends in the name) ended a stripped `<form>` and the rest of
    // its content stayed. A closer is `<`, `/`, the exact name, then a space,
    // `/` or `>`; an opener is `<`, the exact name, then the same.
    #[test]
    fn test_issue_328_lookalike_tags_do_not_end_or_start_stripped_elements() {
        for name in super::STRIP_WITH_CONTENT {
            let upper = name.to_uppercase();
            let lookalikes = [
                format!("<x{name}>"),
                format!("<x{name} a=1>"),
                format!("<x{name}/>"),
                format!("</x{name}>"),
                format!("<{name}-x>"),
                format!("<{name}x>"),
                format!("</{name}-x>"),
                format!("</{name}x>"),
                format!("<x:{name}>"),
                format!("</x:{name}>"),
                format!("<x{upper}>"),
                format!("<{upper}-x>"),
                format!("</{upper}x>"),
            ];
            for look in &lookalikes {
                for (open, close) in [
                    (format!("<{name}>"), format!("</{name}>")),
                    (format!("<{upper}>"), format!("</{name} >")),
                    (format!("<{name} id=1>"), format!("</{upper}/>")),
                ] {
                    let input = format!("a{open}{look}LEAK<b>LEAK</b>{look}LEAK{close}c<p>ok</p>");
                    assert_eq!(super::sanitize_html(&input), "ac<p>ok</p>", "{input:?}");
                    // A look-alike alone, outside any element, is not touched
                    // and never starts a strip.
                    let input = format!("a{look}keep<p>ok</p>");
                    assert_eq!(super::sanitize_html(&input), input, "{input:?}");
                }
            }
        }
        // Through the whole Markdown pipeline.
        let html =
            markdown_to_html_via_blocks("<form><xform>LEAK</xform>LEAK<b>LEAK</b></form>after");
        assert!(!html.contains("LEAK"), "{html}");
        assert!(html.contains("after"), "{html}");
    }

    // Devin finding: consecutive `=` at an attribute boundary was rescanned
    // and copied once per char (quadratic).
    #[test]
    fn test_issue_328_stray_equals_signs_are_linear() {
        let n = 100_000;
        let eq = "=".repeat(n);
        let inputs = [
            format!("<a {eq}>x</a>"),
            format!("<a b{eq}>x</a>"),
            format!("<a {eq}\"{eq}>x</a>"),
            format!("<a b = {eq} c>x</a>"),
            format!("<a {}>x</a>", "= ".repeat(n)),
            format!("<a {}>x</a>", "a=".repeat(n)),
            format!("<svg {eq}>x</svg>"),
            format!("<embed {eq}>"),
        ];
        let start = std::time::Instant::now();
        for input in &inputs {
            let out = super::sanitize_html(input);
            assert!(out.len() <= input.len());
        }
        let took = start.elapsed();
        assert!(took.as_secs() < 10, "took {took:?}");
    }

    // Devin finding: `data-src = "data:..."` had its value replaced with `#`.
    #[test]
    fn test_issue_328_only_exact_url_attributes_are_neutered() {
        let same = [
            "<img data-src = \"data:image/gif;base64,AAAA\">",
            "<img data-src=\"data:image/gif;base64,AAAA\">",
            "<a data-href = javascript:x>",
            "<img srcset=\"data:x 1x\" nosrc=data:x>",
            "<div data-src\t=\t'data:x'>",
        ];
        for s in same {
            assert_eq!(super::sanitize_html(s), s);
        }
        let neutered = [
            (
                "<img src = \"data:image/gif;base64,AAAA\">",
                "<img src = \"#\">",
            ),
            ("<a HREF\n=\n' javascript:x'>", "<a HREF\n=\n'#'>"),
            (
                "<img data-src = \"data:x\" SRC = data:y>",
                "<img data-src = \"data:x\" SRC = #>",
            ),
        ];
        for (input, want) in neutered {
            assert_eq!(super::sanitize_html(input), want);
        }
    }

    // Devin finding: a multiline `<embed>` with `>` in a quoted value left
    // part of the tag behind as text.
    #[test]
    fn test_issue_328_quoted_gt_does_not_end_a_stripped_tag() {
        let cases = [
            ("<embed\n src=\"/manual.pdf\" title=\"Pages > 10\">", ""),
            ("a<embed\tsrc='x' title='>'/>b", "ab"),
            ("a<meta\r\ncontent=\"a>b\" http-equiv=refresh>b", "ab"),
            ("a<base href=\">\">b", "ab"),
            ("a<svg\n title=\"x>y\" onload=alert(1)>b", "ab"),
            ("a<embed title=\">\"></embed title=\">\">b", "ab"),
        ];
        for (input, want) in cases {
            assert_eq!(super::sanitize_html(input), want, "{input:?}");
        }
        let html = markdown_to_html_via_blocks(
            "<div>\n<embed\n src=\"/m.pdf\" title=\"Pages > 10\">\n</div>",
        );
        assert!(!html.contains("10\""), "got: {html}");
        assert!(!html.contains("embed"), "got: {html}");
    }

    const STRIPPED_NAMES: [&str; 14] = [
        "script",
        "iframe",
        "object",
        "form",
        "svg",
        "style",
        "xmp",
        "noembed",
        "noframes",
        "noscript",
        "plaintext",
        "embed",
        "base",
        "meta",
    ];

    // Devin finding: `<p title="<base href='">after</p>` lost everything after
    // the `<base`, because the strippers matched `<name` inside a quoted
    // attribute value of another tag and then ran its (quote-aware) end
    // search from inside the value, into the unmatched inner quote. Text in an
    // attribute value is not markup: such input is safe and must come back
    // byte for byte, with everything after it.
    #[test]
    fn test_issue_328_tag_like_text_in_attribute_values_is_not_stripped() {
        for name in STRIPPED_NAMES {
            // Inner texts that look like an opening, closing or self-closing
            // tag of a stripped element; those with a quote leave it unmatched.
            // `q` is the host attribute's quote, the inner quote is the other.
            for (q, other) in [('"', '\''), ('\'', '"')] {
                let inners = [
                    format!("<{name}>"),
                    format!("<{name} x>"),
                    format!("<{name}/>"),
                    format!("</{name}>"),
                    format!("<{name} x={other}"),
                    format!("<{name} x={other}y"),
                    format!("<{name}/x={other}"),
                    format!("</{name} x={other}"),
                    format!("<{name} a=b x={other}>"),
                    format!("<{name}\n x={other}\n"),
                    format!("<{name} x={other}> <{name}"),
                    format!("<{name}></{name}"),
                ];
                for inner in &inners {
                    let hosts = [
                        format!("<p title={q}{inner}{q}>after</p>"),
                        format!("<a title={q}{inner}{q} href=\"/x\">link <b>b</b></a> tail"),
                        format!("<div class=k alt={q}{inner}{q} id=i>x <i>y</i></div><br>z"),
                        format!("<p title={q}{inner}{q}>a</p><p title={q}{inner}{q}>b</p>"),
                    ];
                    for input in hosts {
                        assert_eq!(super::sanitize_html(&input), input, "{input:?}");
                        let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                        assert!(html.contains(&input), "pipeline {input:?} -> {html:?}");
                    }
                }
            }
        }

        // Real elements next to such text are still stripped, and only they.
        for name in STRIPPED_NAMES {
            let host = format!("<p title=\"<{name} x='\">a</p>");
            let real = if matches!(name, "embed" | "base" | "meta") {
                format!("<{name} href=\"/x\">")
            } else {
                format!("<{name}>evil</{name}>")
            };
            for input in [
                format!("{host}{real}b"),
                format!("{real}{host}b"),
                format!("{host}{real}{host}b"),
            ] {
                let want = input.replace(&real, "");
                assert_eq!(super::sanitize_html(&input), want, "{input:?}");
            }
        }

        // A comment is not markup either; it is kept as is.
        for input in [
            "<!-- <script x=' --><p>after</p>",
            "<!-- </base x=\" --><p>after</p>",
        ] {
            assert_eq!(super::sanitize_html(input), input, "{input:?}");
        }
    }

    // A tokenizer that hides nothing: where a browser sees a real forbidden
    // element (after a raw-text or text element, after a comment, after many
    // blocks that each confuse a naive scan), it must be removed too.
    #[test]
    fn test_issue_328_real_elements_are_still_found_after_confusing_text() {
        let tail = "<iframe src=x></iframe><script>alert(1)</script><base href=x><svg onload=a><form><object></object>";
        let confusing = [
            "<textarea><p title=\"</textarea>",
            "<title><p title='</title>",
            "<style>a{content:\"<b x='\"}</style>",
            "<script>var a=\"<b x='\";</script>",
            "<xmp><b x='</xmp>",
            "<noscript><b x=\"</noscript>",
            "<iframe><b x='</iframe>",
            "<!-- <b x=' -->",
            "<p title=\"<b x='\">t</p>",
            "<p title='<b x=\"'>t</p>",
        ];
        for c in confusing {
            let out = super::sanitize_html(&format!("{c}{tail}after"));
            if let Some(why) = unsafe_reason(&out) {
                panic!("{c:?}: {why}: {out:?}");
            }
            assert!(out.ends_with("after"), "{c:?} -> {out:?}");
            let lower = out.to_ascii_lowercase();
            for name in STRIPPED_NAMES {
                assert!(
                    !lower.contains(&format!("<{name}")),
                    "{c:?} left <{name}: {out:?}"
                );
            }
        }

        // Many blocks that each hide what follows from a naive scan must not
        // run into the pass limit (which would escape the whole input).
        let many = "<script>\"<b x='</script>".repeat(40);
        assert_eq!(
            super::sanitize_html(&format!("{many}<i>ok</i>")),
            "<i>ok</i>"
        );
    }

    // Obfuscated schemes: a browser decodes character references in an
    // attribute value and drops tab/LF/CR and leading C0 controls/spaces when
    // it resolves a URL, so the check must see the value the same way.
    const OBFUSCATED_URIS: &[&str] = &[
        "java&#9;script:alert(1)",
        "java&#09;script:alert(1)",
        "java&#x9;script:alert(1)",
        "java&#x09;script:alert(1)",
        "java&#10;script:alert(1)",
        "java&#13;script:alert(1)",
        "java&Tab;script:alert(1)",
        "java&NewLine;script:alert(1)",
        "jav\tascript:alert(1)",
        "jav\nascript:alert(1)",
        "jav\rascript:alert(1)",
        "java\t\n\rscript:alert(1)",
        " javascript:alert(1)",
        "\tjavascript:alert(1)",
        "\n\n  javascript:alert(1)",
        "\u{0}javascript:alert(1)",
        "\u{1}\u{1f} javascript:alert(1)",
        "&#x6A;avascript:alert(1)",
        "&#x6a;avascript:alert(1)",
        "&#106;avascript:alert(1)",
        "&#106avascript:alert(1)",
        "&#x6A&#x61vascript:alert(1)",
        "&#0000106;avascript:alert(1)",
        "&#x0000006A;avascript:alert(1)",
        "javascript&colon;alert(1)",
        "javascript&#58;alert(1)",
        "javascript&#x3a;alert(1)",
        "javascript&#58alert(1)",
        "JaVaScRiPt:alert(1)",
        "JAVASCRIPT&colon;alert(1)",
        "&#74;&#97;&#86;&#65;&#83;&#67;&#82;&#73;&#80;&#84;&#58;alert(1)",
        "vbscript:msgbox(1)",
        "&#x76;bscript&colon;msgbox(1)",
        "&#9;&#32;&#x64;ata&colon;text/html,<b>x</b>",
        // Encoded C0 controls and spaces are skipped too (Devin finding: only
        // these, not Unicode whitespace; see the benign table).
        "&#32;javascript:alert(1)",
        "&#x20;&#x1;data:text/html,x",
        "&#x1f;javascript:alert(1)",
        "&#9;&#10;&#13;&#1;&#32;vbscript:x",
    ];

    // Benign values must come through byte for byte.
    const BENIGN_URIS: &[&str] = &[
        "https://a.b/java script",
        "https://a.b/java&#9;script:x",
        "#javascript",
        "#javascript:alert(1)",
        "/data:x",
        "./javascript:x",
        "mailto:a@b.c",
        "mailto:a@b.c?subject=javascript:",
        "tel:+123",
        "http://e.test/?q=data:x",
        "/path/javascript&colon;x",
        "javascripts:x",
        "java script:x",
        "javascript",
        "jav&#97;",
        "&amp;#106;avascript:x",
        "&amp;javascript:x",
        "a&#x;b&#;c&bogus;",
        "x?a=1&b=2&amp;c=3",
        "datax:y",
        "https://e.test/a?b=c#d",
        "",
        // A browser strips only C0 controls and U+0020 before the scheme, so
        // a leading U+00A0 or other Unicode space makes these relative paths
        // (the scheme-start state needs an ASCII letter first). Devin finding:
        // `&#160;data:notes.html` was replaced by `#`.
        "&#160;data:notes.html",
        "&#xA0;data:notes.html",
        "&#xa0;javascript:x",
        "\u{a0}javascript:x",
        "\u{a0}data:notes.html",
        "\u{2003}vbscript:x",
        "\u{85}javascript:x",
        "&#x2028;javascript:x",
        "&#8195;data:x",
    ];

    // Unquoted values end at whitespace or `>` and cannot hold quotes.
    fn can_be_unquoted(v: &str) -> bool {
        !v.is_empty()
            && !v
                .chars()
                .any(|c| super::is_html_space(c) || matches!(c, '>' | '"' | '\'' | '=' | '`' | '<'))
    }

    // (attribute-bearing tag templates: tag, attribute)
    const URL_ATTRS: [(&str, &str); 3] = [("a", "href"), ("img", "src"), ("use", "xlink:href")];

    #[test]
    fn test_issue_328_obfuscated_schemes_are_neutered() {
        for &value in OBFUSCATED_URIS {
            for (tag, attr) in URL_ATTRS {
                let mut shapes = vec![
                    (
                        format!("<{tag} {attr}=\"{value}\">"),
                        format!("<{tag} {attr}=\"#\">"),
                    ),
                    (
                        format!("<{tag} {attr}='{value}'>"),
                        format!("<{tag} {attr}='#'>"),
                    ),
                    (
                        format!(
                            "<{tag} ID=\"i\" {} = \"{value}\" alt=\"j\">",
                            attr.to_uppercase()
                        ),
                        format!("<{tag} ID=\"i\" {} = \"#\" alt=\"j\">", attr.to_uppercase()),
                    ),
                ];
                if can_be_unquoted(value) {
                    shapes.push((
                        format!("<{tag} {attr}={value}>"),
                        format!("<{tag} {attr}=#>"),
                    ));
                    shapes.push((
                        format!("<{tag} {attr}={value} alt=x>"),
                        format!("<{tag} {attr}=# alt=x>"),
                    ));
                }
                for (input, want) in shapes {
                    assert_eq!(
                        super::sanitize_html(&input),
                        want,
                        "sanitize_html {input:?}"
                    );
                    // A blank line would end the markdown HTML block.
                    if input.contains("\n\n") {
                        continue;
                    }
                    let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                    assert!(html.contains(&want), "pipeline {input:?} -> {html:?}");
                }
            }
        }
    }

    #[test]
    fn test_issue_328_benign_urls_are_unchanged() {
        for &value in BENIGN_URIS {
            for (tag, attr) in URL_ATTRS {
                let mut shapes = vec![
                    format!("<{tag} {attr}=\"{value}\">"),
                    format!("<{tag} {attr}='{value}'>"),
                ];
                if can_be_unquoted(value) {
                    shapes.push(format!("<{tag} {attr}={value}>"));
                }
                for input in shapes {
                    assert_eq!(super::sanitize_html(&input), input, "{input:?}");
                    let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                    assert!(html.contains(&input), "pipeline {input:?} -> {html:?}");
                }
            }
        }
    }

    // Markdown link/image destinations go through `sanitize_url`; a raw tab or
    // newline inside the scheme is dropped by the browser there too.
    #[test]
    fn test_issue_328_markdown_destinations_with_hidden_scheme_chars() {
        for url in [
            "jav\tascript:alert(1)",
            "\u{1} javascript:alert(1)",
            "vbscript:x",
            "da\tta:text/html,x",
        ] {
            assert_eq!(super::sanitize_url(url), "#", "{url:?}");
        }
        for url in [
            "https://a.b/java script",
            "#javascript",
            "/data:x",
            "mailto:a@b.c",
            "a&#106;b",
            "\u{a0}data:notes.html",
            "\u{2028}javascript:x",
        ] {
            assert_eq!(super::sanitize_url(url), url, "{url:?}");
        }
    }

    // Devin finding "Style removal stops at prefixes": a tag name ends at
    // whitespace, `/` or `>`. `</stylesheet>` does not close `<style>`, and
    // `<styles>` / `</basement>` are other elements that must be left alone.
    #[test]
    fn test_issue_328_tag_names_match_whole_names_only() {
        for name in FORBIDDEN_ELEMENTS {
            let with_content = !matches!(name, "embed" | "base" | "meta");
            for suffix in ["sheet", "x", "-a", "9", "\u{e9}"] {
                // A longer closer name is text in the element's content.
                if with_content {
                    for end in [">", " >", "/>", "\t>", "\n>"] {
                        let input = format!("<{name}>a</{name}{suffix}>b</{name}{end}after");
                        assert_eq!(super::sanitize_html(&input), "after", "{input:?}");
                    }
                    // Another element's opener is not ours.
                    let other = format!("<{name}{suffix}>keep</{name}{suffix}>");
                    assert_eq!(super::sanitize_html(&other), other, "{other:?}");
                } else {
                    let other = format!("<p>a</{name}{suffix}>b<{name}{suffix}>c</p>");
                    assert_eq!(super::sanitize_html(&other), other, "{other:?}");
                }
            }
        }
        // Same through the whole pipeline, with Markdown after the element.
        let md = "<style>\na{}\n</stylesheet>\nb{}\n</style>\n\nafter *x*";
        let html = markdown_to_html_via_blocks(md);
        assert!(!html.contains("a{}") && !html.contains("b{}"), "{html}");
        assert!(html.contains("<em>x</em>"), "{html}");
        // An unterminated closer at the end of the text still closes the element.
        assert_eq!(super::sanitize_html("<style>a{}</style"), "");
        assert_eq!(super::sanitize_html("<p>x</p></base"), "<p>x</p>");
    }

    // Devin finding "Literal textarea content deleted": text typed into a
    // textarea or title is text, even when it looks like a forbidden element.
    #[test]
    fn test_issue_328_forbidden_looking_text_in_text_elements_is_kept() {
        for host in ["textarea", "title"] {
            for inner in [
                "<style>a{}</style>",
                "<script>x</script>",
                "<iframe src=x></iframe>",
                "<base href=x>",
                "</meta>",
                "<svg/onload=x>",
            ] {
                let input = format!("<{host}>{inner}</{host}>");
                let want = format!("<{host}>{}</{host}>", inner.replace('<', "&lt;"));
                assert_eq!(super::sanitize_html(&input), want, "{input:?}");
                assert!(unsafe_reason(&super::sanitize_html(&input)).is_none());
            }
        }
        assert_eq!(
            super::sanitize_html("<textarea><style>a{}</style></textarea><style>b{}</style>c"),
            "<textarea>&lt;style>a{}&lt;/style></textarea>c"
        );
    }

    // Devin finding "Blank lines expose stylesheet text": a `<style>`, `<script>`
    // or `<pre>` HTML block ends at its closing tag, not at a blank line
    // (CommonMark HTML block type 1), so the sanitizer sees the element whole.
    #[test]
    fn test_issue_328_raw_text_blocks_may_contain_blank_lines() {
        for name in ["style", "script"] {
            let md = format!(
                "<{name}>\np {{ color: red; }}\n\n\n  a {{ color: blue; }}\n</{name}>\nafter *x*"
            );
            let html = markdown_to_html_via_blocks(&md);
            assert!(!html.contains("color"), "{name}: {html}");
            assert!(html.contains("<em>x</em>"), "{name}: {html}");
            assert!(unsafe_reason(&html).is_none(), "{name}: {html}");
        }
        // Closer on the first line, blank line, then Markdown: one block ends
        // at the closer line.
        let html = markdown_to_html_via_blocks("<style>a{}</style>\n\n**b**");
        assert_eq!(html, "<p><strong>b</strong></p>\n");
        // `<pre>` keeps its blank lines in one block as well.
        let html = markdown_to_html_via_blocks("<pre>\none\n\ntwo\n</pre>\n\n**b**");
        assert!(html.contains("one\n\ntwo"), "{html}");
        assert!(html.ends_with("<p><strong>b</strong></p>\n"), "{html}");
        // Nothing the block holds can hide a forbidden element that follows it.
        let html = markdown_to_html_via_blocks(
            "<style>\na{}\n\n</style>\n<img src=x onerror=alert(1)>\n\n<iframe src=x></iframe>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // Without a closer the block runs to the end of the text and is
        // sanitized as a whole.
        let html = markdown_to_html_via_blocks(
            "<style>\na{}\n\n<script>alert(1)</script><img src=x onerror=alert(1)>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // A different tag that merely starts the same way is not a raw-text block.
        let html = markdown_to_html_via_blocks("<pre-x>\nA\n\n**b**");
        assert!(html.contains("<strong>b</strong>"), "{html}");
        let html = markdown_to_html_via_blocks("<styles>\nA\n\n**b**");
        assert!(html.contains("<strong>b</strong>"), "{html}");
    }

    // Devin finding: a `<style>`/`<script>` nested in a `<div>` with a blank
    // line inside it. The `<div>` is an HTML block of type 6, which ends at the
    // blank line (CommonMark 4.6), and a type-1 start inside a type-6 block
    // does not start a new block, so the element is split in two blocks, each
    // sanitized alone. The stylesheet text after the blank line is then shown
    // as text: that is CommonMark's reading, and it is inert. What must hold
    // is that no `<style>`/`<script>` element survives either half.
    #[test]
    fn test_issue_328_nested_raw_text_split_by_blank_line_stays_inert() {
        for name in ["style", "script"] {
            let md = format!(
                "<div>\n<{name}>\na {{ color: red; }}\n\nb {{ color: blue; }}\n</{name}>\n</div>\nafter"
            );
            let html = markdown_to_html_via_blocks(&md);
            let lower = html.to_ascii_lowercase();
            assert!(!lower.contains(&format!("<{name}")), "{name}: {html}");
            assert!(!lower.contains(&format!("</{name}")), "{name}: {html}");
            assert!(unsafe_reason(&html).is_none(), "{name}: {html}");
            assert!(html.contains("after"), "{name}: {html}");
        }
        // Script text that is split off is inert text, not markup.
        let html = markdown_to_html_via_blocks(
            "<div>\n<script>\nlet a = 1;\n\nalert(1);\n</script>\n</div>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        assert!(!html.to_ascii_lowercase().contains("<script"), "{html}");
    }

    // Devin finding "Per-character allocations": a big block with nothing to
    // strip must not cost an allocation per character or tag. 1 MB of benign
    // HTML, with confusable (but benign) names thrown in.
    #[test]
    fn test_issue_328_large_benign_block_is_fast() {
        let unit = "<div class=\"box\" data-src=\"x\"><p>text <a href=\"https://e.x/a?b=1&amp;c=2\">link</a> \
                    <img src=\"a.png\" alt=\"x\"> <b>b</b> <styles>s</styles> <basement>q</basement></p>\
                    <!-- c --><textarea>a &lt; b</textarea></div>\n";
        let input = unit.repeat(1_000_000 / unit.len() + 1);
        assert!(input.len() >= 1_000_000);
        let start = std::time::Instant::now();
        let out = super::sanitize_html(&input);
        let took = start.elapsed();
        eprintln!("sanitize_html of {} bytes took {took:?}", input.len());
        assert_eq!(out, input);
        assert!(took.as_secs() < 5, "took {took:?}");
        // The whole pipeline, as one HTML block.
        let start = std::time::Instant::now();
        let html = markdown_to_html_via_blocks(&input);
        let took = start.elapsed();
        eprintln!("markdown_to_html of {} bytes took {took:?}", input.len());
        assert!(html.len() >= input.len() / 2);
        assert!(took.as_secs() < 5, "took {took:?}");
    }

    // CommonMark 0.31.2 section 4.6, the examples that touch HTML block starts
    // and ends. Expected output is the spec's, written out by hand. (Block
    // content is passed through the sanitizer, which leaves these benign
    // inputs unchanged.)
    #[test]
    fn test_issue_328_commonmark_html_block_examples() {
        let cases: [(u32, &str, &str); 13] = [
            // 151: a closing tag of a block element starts a block.
            (151, "</div>\n*foo*\n", "</div>\n*foo*\n"),
            // 152: ... also after a blank line (the `</DIV>` is its own block).
            (
                152,
                "<DIV CLASS=\"foo\">\n\n*Markdown*\n\n</DIV>\n",
                "<DIV CLASS=\"foo\">\n<p><em>Markdown</em></p>\n</DIV>\n",
            ),
            // 169: `<pre ...>` is type 1 and runs to the line holding `</pre>`.
            (
                169,
                "<pre language=\"haskell\"><code>\nimport Text.HTML.TagSoup\n\nmain :: IO ()\nmain = print $ parseTags tags\n</code></pre>\nokay\n",
                "<pre language=\"haskell\"><code>\nimport Text.HTML.TagSoup\n\nmain :: IO ()\nmain = print $ parseTags tags\n</code></pre>\n<p>okay</p>\n",
            ),
            // 171: `<textarea>` is type 1.
            (
                171,
                "<textarea>\n\n*foo*\n\n_bar_\n\n</textarea>\n",
                "<textarea>\n\n*foo*\n\n_bar_\n\n</textarea>\n",
            ),
            // 172: the start tag may continue on the next line. (The sanitizer
            // removes `<style>` with its content, so only `okay` remains; the
            // block still ends at `</style>`, so `okay` is a paragraph.)
            (
                172,
                "<style\n  type=\"text/css\">\nh1 {color:red;}\n\np {color:blue;}\n</style>\nokay\n",
                "<p>okay</p>\n",
            ),
            // 176: the block ends at the line holding the closer.
            (
                176,
                "<style>p{color:red;}</style>\n*foo*\n",
                "<p><em>foo</em></p>\n",
            ),
            // 178: text after the closer, on its line, belongs to the block
            // (so `1. *bar*` is neither a list nor emphasis; the sanitizer
            // removes the script element itself).
            (178, "<script>\nfoo\n</script>1. *bar*\n", "1. *bar*\n"),
            // 183: four spaces of indentation is a code block, not a comment
            // block. (This crate renders a code block without the final `\n`
            // inside `<code>`; the spec's example has it.)
            (
                183,
                "  <!-- foo -->\n\n    <!-- foo -->\n",
                "  <!-- foo -->\n<pre><code>&lt;!-- foo --&gt;</code></pre>\n",
            ),
            // 184: the same for an indented `<div>`.
            (
                184,
                "  <div>\n\n    <div>\n",
                "  <div>\n<pre><code>&lt;div&gt;</code></pre>\n",
            ),
            (
                185,
                "Foo\n<div>\nbar\n</div>\n",
                "<p>Foo</p>\n<div>\nbar\n</div>\n",
            ),
            (
                186,
                "<div>\nbar\n</div>\n*foo*\n",
                "<div>\nbar\n</div>\n*foo*\n",
            ),
            (
                188,
                "<div>\n\n*Emphasized* text.\n\n</div>\n",
                "<div>\n<p><em>Emphasized</em> text.</p>\n</div>\n",
            ),
            (
                189,
                "<div>\n*Emphasized* text.\n</div>\n",
                "<div>\n*Emphasized* text.\n</div>\n",
            ),
        ];
        for (example, md, expected) in cases {
            assert_eq!(
                markdown_to_html_via_blocks(md),
                expected,
                "CommonMark example {example}: {md:?}"
            );
        }
    }

    // Devin finding "Escaped wrapper tags after preformatted blocks": a
    // wrapper's closer after a `<pre>` block starts a block of its own
    // (CommonMark type 6 begins with `</div`), so it is markup, not text.
    #[test]
    fn test_issue_328_wrapper_closer_after_pre_block_is_markup() {
        let html = markdown_to_html_via_blocks("<div>\n\n<pre>\nx\n</pre>\n</div>\n\n**b**");
        assert_eq!(
            html,
            "<div>\n<pre>\nx\n</pre>\n</div>\n<p><strong>b</strong></p>\n"
        );
        assert!(!html.contains("&lt;"), "{html}");
        // Same for the other wrapper elements, in any case.
        for name in ["div", "table", "form", "iframe", "object", "svg", "DIV"] {
            let html = markdown_to_html_via_blocks(&format!("<pre>\nx\n</pre>\n</{name}>"));
            assert!(!html.contains("&lt;"), "{name}: {html}");
        }
        // A `</div>` also interrupts a paragraph, as in CommonMark.
        let html = markdown_to_html_via_blocks("text\n</div>\nmore");
        assert_eq!(html, "<p>text</p>\n</div>\nmore\n");
    }

    // Devin finding "Indented code absorbs following Markdown": four columns
    // of indentation (spaces or a tab) make an indented code block, so an
    // indented `<style>` neither starts a raw-text block nor swallows what
    // follows it.
    #[test]
    fn test_issue_328_indented_raw_text_tags_are_code() {
        for name in ["style", "script", "pre", "textarea"] {
            for indent in ["    ", "\t"] {
                let md = format!("{indent}<{name}>\n\n# Next");
                let html = markdown_to_html_via_blocks(&md);
                assert_eq!(
                    html,
                    format!("<pre><code>&lt;{name}&gt;</code></pre>\n<h1>Next</h1>\n"),
                    "{md:?}"
                );
            }
            // Three columns is still HTML.
            let html = markdown_to_html_via_blocks(&format!("   <{name}>\n\n# Next"));
            assert!(html.contains("# Next"), "{name}: {html}");
        }
    }

    // Devin finding "Multiline pre closer gets dropped": CommonMark ends a
    // type 1 block only at `</pre>` with its `>` on the same line, so
    // `</pre\n>` does not end it. The block then runs on to a later `</pre>`
    // or the end of the text, and is sanitized as one unit.
    #[test]
    fn test_issue_328_split_closer_does_not_end_raw_text_block() {
        let html = markdown_to_html_via_blocks("<pre>\nx\n</pre\n>\n# Next\n</pre>\n# After");
        assert!(html.contains("# Next"), "{html}");
        assert!(html.ends_with("<h1>After</h1>\n"), "{html}");
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // No closer at all: to the end of the text.
        let html = markdown_to_html_via_blocks("<pre>\nx\n</pre\n>\n# Next");
        assert!(html.contains("# Next"), "{html}");
        // Nothing in the longer block can hide markup or handlers.
        for tail in [
            "<script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "<a href=\"javascript:alert(1)\">x</a>",
            "<iframe src=x></iframe>",
        ] {
            for md in [
                format!("<pre>\n</pre\n>\n\n{tail}"),
                format!("<pre>\n</pre\n>\n\n{tail}\n</pre>\n{tail}"),
                format!("<textarea>\n</textarea\n>\n\n{tail}"),
                format!("<style>\n</style\n>\n\n{tail}"),
            ] {
                let html = markdown_to_html_via_blocks(&md);
                assert!(unsafe_reason(&html).is_none(), "{md:?} -> {html}");
            }
        }
        // The line that does carry `</pre>` (any case) ends the block.
        let html = markdown_to_html_via_blocks("<PRE>\nx\n</Pre>\n# Next");
        assert!(html.ends_with("<h1>Next</h1>\n"), "{html}");
    }

    // Devin finding "False style closer deletes content": the closer search
    // starts after the end of the opening tag, so a `</style` inside a quoted
    // (or unquoted) attribute value of the opener is not the closer. (Fixed in
    // f0590a23; pinned here for `<style>` and the other raw-text elements.)
    #[test]
    fn test_issue_328_closer_text_in_raw_text_opener_attribute_is_not_a_closer() {
        for name in ["style", "script", "xmp", "noscript"] {
            for opener in [
                format!("<{name} a=\"</{name}>\">"),
                format!("<{name} a='</{name}>'>"),
                format!("<{name} a=</{name}>>"),
                format!("<{name} a=\"</{name} \">"),
            ] {
                let input = format!("a{opener}LEAK</{name}>c<p>ok</p>");
                assert_eq!(super::sanitize_html(&input), "ac<p>ok</p>", "{input:?}");
            }
            // An unmatched quote in the opener never closes: a browser drops
            // the rest of the text as part of the tag, and so do we.
            let input = format!("a<p>x</p><{name} a=\"</{name}>LEAK</{name}>c");
            assert_eq!(super::sanitize_html(&input), "a<p>x</p>", "{input:?}");
        }
    }
}
