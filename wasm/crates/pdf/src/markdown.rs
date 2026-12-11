use std::ops::Range;

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

/// Block quotes and lists, together, open at once past which the translator
/// stops nesting them: a deeper one adds no level, and its content stays in
/// the one around it.
///
/// Typst refuses a document nested too deep ("maximum show rule depth
/// exceeded"), and the wasm build overflows its stack well before 500 levels.
/// Measured on Typst 0.14.2, a plain document compiles up to 63 nested quotes
/// or 31 nested lists, and with both, up to 30 pairs of a quote and a list, or
/// 31 quotes with 31 lists inside. 16 levels of either kind, or of both
/// together, is about a quarter of the most that compiled, which leaves room
/// for what a level holds (marks, links, a table: see
/// `the_deepest_nesting_allowed_compiles_with_marked_up_content`). Real
/// documents stay under a handful.
const MAX_NESTING: usize = 16;

/// Translate a Markdown string into Typst markup.
///
/// Covers the v1 construct set from
/// docs/superpowers/specs/2026-05-22-markdown-to-pdf-typst-design.md
/// §"Markdown → Typst translation". Constructs outside that set
/// (raw HTML, images, math) are silently dropped.
///
/// Injection safety: user-controlled text only ever reaches the Typst source
/// in one of two forms, both of which are inert:
/// - markup text, via [`escape_typst`], which backslash-escapes every ASCII
///   punctuation character that has (or could gain) markup meaning; and
/// - Typst string literals (link targets, inline/block code, code-block
///   language), via [`typst_str`], which escapes `\` and `"` plus control
///   characters.
/// No user text is ever placed in Typst code mode unquoted, and code spans no
/// longer use backtick delimiters, so no delimiter in user text can close them.
///
/// Link safety: a link becomes `#link(..)` only when its scheme is `http`,
/// `https` or `mailto` (see [`link_target`]). Any other scheme, such as
/// `javascript:` or `data:`, and scheme-less (relative or `#anchor`) targets
/// keep only the link text, so they never reach the PDF's URI actions or the
/// preview SVG's `<a href>`.
pub fn md_to_typst(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, opts);

    let mut out = Out::default();
    let mut blanks = BlankLines::default();
    // Item and block-quote nesting, innermost last: a paragraph directly in
    // an item is what makes its list loose.
    let mut parents: Vec<Parent> = vec![];
    let mut in_table_header = false;
    let mut code_block: Option<CodeBlock> = None;
    // Whether each open block quote added a Typst level, outermost first.
    let mut quotes: Vec<bool> = vec![];
    // Images are dropped with everything inside their alt text, which can
    // hold marks, code, line breaks and further images.
    let mut image_depth = 0usize;

    for (event, range) in parser.into_offset_iter() {
        if image_depth > 0 {
            match event {
                Event::Start(Tag::Image { .. }) => image_depth += 1,
                Event::End(TagEnd::Image) => image_depth -= 1,
                _ => {}
            }
            continue;
        }
        if blanks.observe(md, &event, &range) {
            out.mark_loose();
        }
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                out.open_block(true);
                out.put(&"=".repeat(level as usize));
                out.put(" ");
            }
            Event::End(TagEnd::Heading(_)) => out.end_line("\n\n"),

            Event::Start(Tag::Paragraph) => {
                if parents.last() == Some(&Parent::Item) {
                    out.mark_loose();
                }
            }
            Event::End(TagEnd::Paragraph) => out.end_line("\n\n"),

            // Function calls, not `_`/`*` markup: Typst only closes those
            // at a word boundary, so `*API*s` would leave the strong text
            // unclosed and fail the document.
            Event::Start(Tag::Emphasis) => out.put("#emph["),
            Event::End(TagEnd::Emphasis) => out.put("]"),

            Event::Start(Tag::Strong) => out.put("#strong["),
            Event::End(TagEnd::Strong) => out.put("]"),

            Event::Code(s) => {
                out.put("#raw(");
                out.put(&typst_str(&s));
                out.put(", block: false)");
            }

            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_string(),
                    pulldown_cmark::CodeBlockKind::Indented => String::new(),
                };
                code_block = Some(CodeBlock { lang, text: String::new() });
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(block) = code_block.take() {
                    // pulldown-cmark keeps the trailing newline of the last
                    // line; a block-level raw renders it as an empty line.
                    let text = block.text.strip_suffix('\n').unwrap_or(&block.text);
                    out.open_block(true);
                    out.put("#raw(");
                    out.put(&typst_str(text));
                    out.put(", block: true");
                    if !block.lang.is_empty() {
                        out.put(", lang: ");
                        out.put(&typst_str(&block.lang));
                    }
                    out.put(")");
                    out.end_line("\n\n");
                }
            }

            Event::Start(Tag::List(start)) => {
                let kind = match start {
                    Some(_) => ListKind::Ordered,
                    None => ListKind::Bullet,
                };
                out.open_list(kind, start);
            }
            Event::End(TagEnd::List(_)) => out.close_list(),
            Event::Start(Tag::Item) => {
                out.open_item();
                parents.push(Parent::Item);
            }
            Event::End(TagEnd::Item) => {
                parents.pop();
                out.close_item();
            }

            Event::Start(Tag::Link { link_type, dest_url, .. }) => {
                // A dropped link still wraps its label in a content block, so
                // markup inside it stays bounded by the link text.
                match link_target(link_type, &dest_url) {
                    Some(target) => {
                        out.put("#link(");
                        out.put(&typst_str(&target));
                        out.put(")[");
                    }
                    None => out.put("#["),
                }
            }
            Event::End(TagEnd::Link) => out.put("]"),

            Event::Start(Tag::BlockQuote(_)) => {
                let nested = out.open_quote();
                // Also when it adds no level: its text must not run on from
                // the text of a tight item.
                out.open_block(false);
                if nested {
                    out.put("#quote[");
                    out.end_line("\n");
                }
                quotes.push(nested);
                parents.push(Parent::Quote);
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                parents.pop();
                if quotes.pop() == Some(true) {
                    out.close_quote();
                    out.end_line("\n");
                    out.put("]");
                    out.end_line("\n\n");
                }
            }

            Event::Rule => {
                out.open_block(true);
                out.put("#line(length: 100%)");
                out.end_line("\n\n");
            }

            Event::SoftBreak => out.put(" "),
            Event::HardBreak => {
                out.put(" \\");
                out.end_line("\n");
            }

            Event::Text(s) => {
                if let Some(block) = code_block.as_mut() {
                    block.text.push_str(&s);
                } else {
                    out.put(&escape_typst(&s));
                }
            }

            // v1 explicit no-ops:
            Event::Html(_) | Event::InlineHtml(_) => {}
            Event::Start(Tag::Image { .. }) => image_depth = 1,
            Event::TaskListMarker(_) => {}
            Event::FootnoteReference(_) => {}
            Event::Start(Tag::FootnoteDefinition(_)) => {}
            Event::End(TagEnd::FootnoteDefinition) => {}
            Event::Start(Tag::Strikethrough) | Event::End(TagEnd::Strikethrough) => {}

            // GFM tables:
            Event::Start(Tag::Table(alignments)) => {
                out.open_block(true);
                out.put(&format!("#table(columns: {},", alignments.len()));
                out.end_line("\n");
            }
            Event::End(TagEnd::Table) => {
                out.put(")");
                out.end_line("\n\n");
            }
            Event::Start(Tag::TableHead) => {
                in_table_header = true;
            }
            Event::End(TagEnd::TableHead) => {
                in_table_header = false;
            }
            Event::Start(Tag::TableRow) | Event::End(TagEnd::TableRow) => {}
            Event::Start(Tag::TableCell) => {
                if in_table_header {
                    out.put("[*");
                } else {
                    out.put("[");
                }
            }
            Event::End(TagEnd::TableCell) => {
                if in_table_header {
                    out.put("*], ");
                } else {
                    out.put("], ");
                }
            }

            _ => {} // other event variants are no-ops in v1
        }
    }

    out.buf
}

/// A block that closed in a list item, or an item that closed in a list.
#[derive(Clone, Copy)]
struct Closed {
    /// Where its source ends.
    end: usize,
    /// It ends with a blank line, or with a nested list that does.
    blank_after: bool,
}

enum Open {
    List(Option<Closed>),
    Item(Option<Closed>),
    Quote,
}

/// Finds the blank lines that make a list loose.
///
/// Markdown makes a list loose when a blank line separates two of its items,
/// or two blocks directly in one item. pulldown-cmark shows that only by
/// wrapping the text of the items in paragraphs, so a list whose items hold no
/// text (a quote, a code block) looks tight in the events. This reads the
/// blank lines from the source offsets instead.
#[derive(Default)]
struct BlankLines {
    open: Vec<Open>,
}

impl BlankLines {
    /// Take the next event. Returns true when it shows that the innermost list
    /// open is loose.
    fn observe(&mut self, md: &str, event: &Event, range: &Range<usize>) -> bool {
        let mut loose = false;
        match event {
            Event::Start(Tag::Item) => {
                if let Some(Open::List(Some(prev))) = self.open.last() {
                    // An item with no block ends with its marker's line, so the
                    // blank line after it is between the two items.
                    loose = prev.blank_after || blank_line_in(md, prev.end, range.start);
                }
                self.open.push(Open::Item(None));
            }
            Event::Start(Tag::List(_)) => {
                loose = self.gap_before_block(md, range.start);
                self.open.push(Open::List(None));
            }
            Event::Start(Tag::BlockQuote(_)) => {
                loose = self.gap_before_block(md, range.start);
                self.open.push(Open::Quote);
            }
            Event::Start(
                Tag::Paragraph | Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::Table(_) | Tag::HtmlBlock,
            ) => loose = self.gap_before_block(md, range.start),
            Event::Rule => {
                loose = self.gap_before_block(md, range.start);
                self.closed_block(range.end, false);
            }
            Event::End(TagEnd::Item) => {
                let Some(Open::Item(last)) = self.open.pop() else { return false };
                // The item's own last block ends where its last line does,
                // and what is left up to the end of the item is blank lines.
                let blank_after = last.is_some_and(|c| c.blank_after || blank_line_in(md, c.end, range.end));
                if let Some(Open::List(prev)) = self.open.last_mut() {
                    *prev = Some(Closed { end: range.end, blank_after });
                }
            }
            Event::End(TagEnd::List(_)) => {
                let Some(Open::List(last)) = self.open.pop() else { return false };
                self.closed_block(range.end, last.is_some_and(|c| c.blank_after));
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                self.open.pop();
                self.closed_block(range.end, false);
            }
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::Table | TagEnd::HtmlBlock,
            ) => self.closed_block(range.end, false),
            _ => {}
        }
        loose
    }

    /// A block starts directly in an item: a blank line since the block
    /// before it makes the list loose.
    fn gap_before_block(&self, md: &str, start: usize) -> bool {
        match self.open.last() {
            Some(Open::Item(Some(prev))) => prev.blank_after || blank_line_in(md, prev.end, start),
            _ => false,
        }
    }

    fn closed_block(&mut self, end: usize, blank_after: bool) {
        if let Some(Open::Item(last)) = self.open.last_mut() {
            *last = Some(Closed { end, blank_after });
        }
    }
}

/// Whether `md[from..to]` holds a blank line. A line counts as blank when only
/// spaces, tabs and the `>` of the quotes around the list are on it. The text
/// before the first line break is the rest of the line `from` is on, unless
/// `from` starts a line; the text after the last is the start of the line `to`
/// is on, so neither is a line of its own. A line ends in `\n`, `\r\n` or `\r`.
fn blank_line_in(md: &str, from: usize, to: usize) -> bool {
    if from >= to {
        return false;
    }
    let bytes = md.as_bytes();
    let at_line_start =
        from == 0 || bytes[from - 1] == b'\n' || (bytes[from - 1] == b'\r' && bytes[from] != b'\n');
    let gap = md[from..to].replace("\r\n", "\n");
    let mut lines = gap.split(['\n', '\r']).peekable();
    let mut first = true;
    while let Some(line) = lines.next() {
        let whole = lines.peek().is_some() && (!first || at_line_start);
        first = false;
        if whole && line.chars().all(|c| matches!(c, ' ' | '\t' | '>')) {
            return true;
        }
    }
    false
}

enum ListKind {
    Bullet,
    Ordered,
}

struct List {
    kind: ListKind,
    /// The number of the first item of an ordered list, until it is written.
    /// Only that item carries one: Typst counts on from it, and a number on
    /// every list's first item keeps two lists in a row (`1.` then `1)`),
    /// which Typst would otherwise join, apart.
    first_number: Option<u64>,
    /// The list is nested past [`MAX_NESTING`]: its items add no marker and
    /// no level, so their content stays in the item around it.
    flat: bool,
    /// Markdown made this list loose, which pulldown-cmark shows by wrapping
    /// the inline content of every item in a paragraph. An item with no
    /// inline content (only a code block, say) shows nothing, so a list whose
    /// items are all like that stays tight.
    loose: bool,
    /// Where each item closed so far ended, while the list still looked
    /// tight, so a blank line can be put there once a later item shows it is
    /// loose.
    item_ends: Vec<usize>,
}

#[derive(PartialEq)]
enum Parent {
    Item,
    Quote,
}

/// The Typst source being written, and the lists open at its end.
///
/// Typst nests a list by indenting its markers and ends a list item at the
/// first line that is not indented past its marker. So every line of an
/// item's content, whatever block or inline starts it, is indented to the
/// item's depth; [`Out::put`] does that lazily, when something is written
/// at the start of a line. Typst also makes a list wide when a blank line
/// separates two of its items and tight otherwise, so the blank lines
/// between items follow the Markdown list's looseness, not whatever blank
/// line the last block of an item left behind.
#[derive(Default)]
struct Out {
    buf: String,
    lists: Vec<List>,
    /// Where the newest item's marker ends: a block that starts right there
    /// shares the marker's line.
    marker_end: Option<usize>,
    /// Where the output ended when the last list closed. A list that opens
    /// at that same offset follows it directly.
    list_end: Option<usize>,
    /// Block quotes and lists open that added a level, which is what
    /// [`MAX_NESTING`] limits.
    depth: usize,
    /// How many of those are lists, which is how far an item's lines are
    /// indented.
    list_depth: usize,
}

impl Out {
    /// Write content, indenting it to the open item first if it starts a
    /// line.
    fn put(&mut self, s: &str) {
        if !self.lists.is_empty() && self.buf.ends_with('\n') {
            self.buf.push_str(&"  ".repeat(self.list_depth));
        }
        self.buf.push_str(s);
    }

    /// End the current line (`"\n"`) or paragraph (`"\n\n"`).
    fn end_line(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    /// Start a block on a line of its own, or on the marker's line when it
    /// is the first thing in an item. Outside a list, `blank_before` keeps
    /// the empty line some blocks have always started with.
    fn open_block(&mut self, blank_before: bool) {
        if self.lists.is_empty() {
            if blank_before {
                self.buf.push('\n');
            }
        } else if self.marker_end != Some(self.buf.len()) && !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
    }

    fn open_list(&mut self, kind: ListKind, start: Option<u64>) {
        // A nested list in a tight item follows the item text with no
        // paragraph end; it must start on a line of its own.
        if !self.lists.is_empty() && !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
        let flat = self.depth >= MAX_NESTING;
        // Typst joins list items across blank lines into one list, and makes
        // all of it wide if any two items are apart. Two Markdown lists in a
        // row (`1.` then `1)`, `-` then `*`) would merge, so an element that
        // is not a list item goes between them. It takes no space.
        if !flat && self.list_end == Some(self.buf.len()) {
            self.put("#v(0pt)");
            self.end_line("\n\n");
        }
        if !flat {
            self.depth += 1;
            self.list_depth += 1;
        }
        self.lists.push(List { kind, first_number: start, flat, loose: false, item_ends: vec![] });
    }

    /// A block quote opens. Returns whether it adds a level: past
    /// [`MAX_NESTING`] its content stays in the quote or list around it.
    fn open_quote(&mut self) -> bool {
        let nested = self.depth < MAX_NESTING;
        if nested {
            self.depth += 1;
        }
        nested
    }

    fn close_quote(&mut self) {
        self.depth -= 1;
    }

    fn close_list(&mut self) {
        if self.lists.pop().is_some_and(|list| !list.flat) {
            self.depth -= 1;
            self.list_depth -= 1;
        }
        // The enclosing item ends the line itself.
        if self.lists.is_empty() {
            self.buf.push('\n');
        }
        self.list_end = Some(self.buf.len());
    }

    fn open_item(&mut self) {
        // Past the cap Typst stops nesting, and an item adds only its
        // content, so output stays linear in the input: `- - - …` on one
        // line would otherwise write a marker per level.
        if self.lists.last().is_some_and(|l| l.flat) {
            return;
        }
        let depth = self.list_depth;
        let marker = match self.lists.last_mut() {
            Some(List { kind: ListKind::Ordered, first_number, .. }) => match first_number.take() {
                Some(n) => format!("{n}. "),
                None => "+ ".to_string(),
            },
            _ => "- ".to_string(),
        };
        self.buf.push_str(&"  ".repeat(depth.saturating_sub(1)));
        self.buf.push_str(&marker);
        self.marker_end = Some(self.buf.len());
    }

    fn close_item(&mut self) {
        // The item's last block, or a nested item that closed just before,
        // may already have ended the line or left a blank one.
        while self.buf.ends_with("\n\n") {
            self.buf.pop();
        }
        if !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
        let end = self.buf.len();
        match self.lists.last_mut() {
            Some(list) if list.loose => self.buf.push('\n'),
            Some(list) => list.item_ends.push(end),
            None => {}
        }
    }

    /// The innermost list is loose: put a blank line after every item of it
    /// closed so far, and after the ones still to close.
    fn mark_loose(&mut self) {
        let Some(list) = self.lists.last_mut() else { return };
        if list.loose {
            return;
        }
        list.loose = true;
        let ends = std::mem::take(&mut list.item_ends);
        let Some(&first) = ends.first() else { return };
        // Rebuild everything after the first item once, rather than insert
        // at each offset and shift the rest of the output every time.
        let tail = self.buf.split_off(first);
        self.buf.reserve(tail.len() + ends.len());
        let mut from = first;
        for &end in &ends {
            self.buf.push_str(&tail[from - first..end - first]);
            self.buf.push('\n');
            from = end;
        }
        self.buf.push_str(&tail[from - first..]);
        let shift = ends.len();
        if let Some(m) = self.marker_end.as_mut() {
            *m += shift;
        }
        // A sublist that closed in the item still open is after them all.
        if let Some(end) = self.list_end.as_mut().filter(|end| ends.last().is_some_and(|last| **end > *last)) {
            *end += shift;
        }
    }
}

struct CodeBlock {
    lang: String,
    text: String,
}

/// Schemes a link may keep in the PDF and its preview.
const ALLOWED_LINK_SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// The target to emit for a link, or `None` to keep only its text.
///
/// pulldown-cmark has already decoded entities and backslash escapes in
/// `dest_url`, so `java&#115;cript:` arrives here as `javascript:`. The scheme
/// (everything before the first `:` of the trimmed URL) must equal an allowed
/// scheme ignoring ASCII case; a URL with no `:` has no scheme and is dropped.
/// Email autolinks (`<a@b.c>`) carry a bare address, not a URI, so they get
/// `mailto:` and a percent-encoded address (RFC 6068): a `#` or `?` in the
/// local part would otherwise end the recipient.
fn link_target(link_type: LinkType, dest_url: &str) -> Option<String> {
    let url = dest_url.trim();
    let target = if link_type == LinkType::Email {
        format!("mailto:{}", percent_encode_address(url))
    } else {
        // Browsers drop tabs and line feeds anywhere in a URL before they
        // read it, so they are not part of the destination: removing them
        // keeps it, and percent-encoding them would change it.
        let url: String = url.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
        let (scheme, _) = url.split_once(':')?;
        if !ALLOWED_LINK_SCHEMES.iter().any(|allowed| scheme.eq_ignore_ascii_case(allowed)) {
            return None;
        }
        percent_encode_unsafe(&url)
    };
    // Typst refuses a longer URL and, with it, the whole document. Encoding
    // can lengthen one that was within the limit, so the limit is checked on
    // what is written; the link text stays.
    (target.len() <= MAX_LINK_BYTES).then_some(target)
}

/// The longest link target Typst accepts (`URL is too long` past it).
const MAX_LINK_BYTES: usize = 8000;

/// Percent-encode the characters a URL may not hold and an `href="…"` cannot
/// carry as they are: `<`, `>`, `"`, spaces and the other control characters.
/// Browsers encode them the same way when they follow the link, so the target
/// does not change. `&` stays: it separates query parameters, and the preview
/// SVG escapes it (see `compile::escape_svg_hrefs`).
fn percent_encode_unsafe(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        if matches!(c, '<' | '>' | '"' | ' ') || c.is_ascii_control() {
            out.push_str(&format!("%{:02X}", c as u8));
        } else {
            out.push(c);
        }
    }
    out
}

/// Percent-encode every byte of an email address except URI unreserved
/// characters and the `@` separator.
fn percent_encode_address(addr: &str) -> String {
    let mut out = String::with_capacity(addr.len());
    for b in addr.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'@') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Escape text for Typst *markup* mode.
///
/// Typst's lexer treats `\` followed by any non-whitespace character as an
/// escape for that literal character (see typst-syntax `Lexer::backslash`),
/// so escaping is always safe. We escape every ASCII punctuation character
/// rather than an allow-list of "known" markup characters: besides the
/// obvious `# $ [ ] * _ \``, Typst markup also gives meaning to `<label>`,
/// `@ref`, `//` / `/*` comments, line-start `=`, `-`, `+`, `/`, `1.` and
/// shorthands (`~`, `--`, `...`), and `(` / `.` directly after an embedded
/// expression like `#link(..)[..]` continue that expression. The only
/// punctuation left unescaped is `'` and `"`, which merely become smart
/// quotes. `\u{..}` is unreachable because `u` is never escaped and a literal
/// `\` is always doubled.
fn escape_typst(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_punctuation() && c != '\'' && c != '"' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Render `s` as a Typst string literal (including the surrounding quotes).
fn typst_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        assert_eq!(md_to_typst(""), "");
    }

    #[test]
    fn heading_levels() {
        let out = md_to_typst("# h1\n## h2\n### h3");
        assert!(out.contains("= h1"));
        assert!(out.contains("== h2"));
        assert!(out.contains("=== h3"));
    }

    #[test]
    fn paragraph() {
        let out = md_to_typst("Hello world.");
        assert!(out.contains("Hello world\\."), "got: {out}");
    }

    #[test]
    fn bold_and_italic() {
        let out = md_to_typst("**bold** and *italic*");
        assert!(out.contains("#strong[bold]"), "got: {out}");
        assert!(out.contains("#emph[italic]"), "got: {out}");
    }

    #[test]
    fn strong_and_emphasis_ending_inside_a_word_compile() {
        // Typst only closes `*`/`_` markup at a word boundary, so `*API*s`
        // left the strong text unclosed and failed the whole document (#350).
        compiles("**API**s, *it*x, __a__b and _c_d").unwrap();
        let out = md_to_typst("**API**s");
        assert!(out.contains("#strong[API]s"), "got: {out}");
    }

    #[test]
    fn nested_list_starts_on_its_own_line() {
        // A tight item has no paragraph end, so the nested list used to run
        // into the parent text: `- parent- child` (#350).
        let out = md_to_typst("- parent
  - child
- next");
        assert!(out.contains("- parent
  - child
"), "got: {out}");
        assert!(out.contains("- next"), "got: {out}");
        compiles("- parent
  - child
    1. deep
- next").unwrap();
    }

    #[test]
    fn inline_code() {
        let out = md_to_typst("Hello `code`.");
        assert!(out.contains("#raw(\"code\", block: false)"), "got: {out}");
    }

    #[test]
    fn fenced_code_block() {
        let out = md_to_typst("```rust\nfn main() {}\n```");
        assert!(
            out.contains("#raw(\"fn main() {}\", block: true, lang: \"rust\")"),
            "got: {out}"
        );
    }

    #[test]
    fn bullet_list() {
        let out = md_to_typst("- one\n- two");
        assert!(out.contains("- one"));
        assert!(out.contains("- two"));
    }

    #[test]
    fn numbered_list() {
        let out = md_to_typst("1. one\n2. two");
        // The first item carries the list's number; Typst counts on from it.
        assert!(out.contains("1. one"), "got: {out}");
        assert!(out.contains("+ two"), "got: {out}");
    }

    #[test]
    fn link() {
        let out = md_to_typst("[example](https://example.com)");
        assert!(out.contains("#link(\"https://example.com\")[example]"));
    }

    #[test]
    fn block_quote() {
        let out = md_to_typst("> quoted");
        assert!(out.contains("#quote["));
        assert!(out.contains("quoted"));
    }

    #[test]
    fn horizontal_rule() {
        let out = md_to_typst("---");
        assert!(out.contains("#line(length: 100%)"));
    }

    #[test]
    fn hard_break() {
        let out = md_to_typst("line  \nbreak");
        assert!(out.contains("\\\n"));
    }

    #[test]
    fn typst_special_chars_escaped() {
        let out = md_to_typst("Price is $5 and #1");
        assert!(out.contains("\\$5"));
        assert!(out.contains("\\#1"));
    }

    #[test]
    fn raw_html_dropped() {
        let out = md_to_typst("Hello <span>world</span>!");
        assert!(out.contains("Hello"));
        assert!(out.contains("!"));
        assert!(!out.contains("<span>"));
    }

    #[test]
    fn image_dropped() {
        let out = md_to_typst("![sunset photo](url.png)");
        assert!(!out.contains("url.png"));
        assert!(!out.contains("sunset photo"), "alt text should not leak, got: {}", out);
    }

    #[test]
    fn code_block_preserves_typst_chars() {
        let out = md_to_typst("```rust\nlet x = arr[0];\nlet h = #1;\n```");
        assert!(out.contains("arr[0]"), "expected literal '[' in code, got: {}", out);
        assert!(out.contains("#1"), "expected literal '#' in code, got: {}", out);
        assert!(!out.contains("\\["), "did not expect escaped '[' in code, got: {}", out);
        assert!(!out.contains("\\#"), "did not expect escaped '#' in code, got: {}", out);
    }

    #[test]
    fn task_list_is_plain_bullet_no_double_marker() {
        let out = md_to_typst("- [ ] todo\n- [x] done");
        assert!(out.contains("- todo"), "got: {}", out);
        assert!(out.contains("- done"), "got: {}", out);
        assert!(!out.contains("- - "), "double-marker bug detected: {}", out);
    }

    #[test]
    fn strikethrough_emits_text_no_decoration() {
        let out = md_to_typst("~~deleted~~");
        assert!(out.contains("deleted"));
        // For v1, strikethrough is dropped; text content emits naturally.
        // No assertion about decoration — just confirming no panic and text survives.
    }

    #[test]
    fn gfm_table() {
        let md = "| a | b |\n|---|---|\n| 1 | 2 |";
        let out = md_to_typst(md);
        assert!(out.contains("#table(columns: 2"), "got: {}", out);
        assert!(out.contains("[*a*]"));
        assert!(out.contains("[1]"));
        assert!(out.contains("[2]"));
    }

    // ---- Typst injection / break-out regression tests ----
    // Each payload tries to escape into Typst code mode and call
    // `panic("pwned")`. If the escape works, compilation fails with a panic
    // diagnostic; when the translator is safe, the document compiles.

    fn compiles(md: &str) -> Result<(), String> {
        let typst = md_to_typst(md);
        crate::compile::compile(typst.clone())
            .map(|_| ())
            .map_err(|e| format!("{e}\n--- typst source ---\n{typst}"))
    }

    #[test]
    fn link_dest_quote_cannot_break_out() {
        compiles(r#"[x](https://a"+panic("pwned")+")"#).unwrap();
    }

    #[test]
    fn link_dest_trailing_backslash_cannot_break_out() {
        compiles(r#"[x](<https://a\\>) and more"#).unwrap();
    }

    #[test]
    fn inline_code_with_backticks_cannot_break_out() {
        compiles(r#"`` `#panic("pwned")` ``"#).unwrap();
    }

    #[test]
    fn code_block_with_inner_fence_cannot_break_out() {
        compiles("````\n```\n#panic(\"pwned\")\n```\n````").unwrap();
    }

    #[test]
    fn code_block_lang_cannot_break_out() {
        compiles("```a\"+panic(\"pwned\")+\"\nx\n```").unwrap();
    }

    #[test]
    fn text_comment_markers_do_not_swallow_markup() {
        let md = "[a /* b](https://example.com) and c // d";
        compiles(md).unwrap();
        let out = md_to_typst(md);
        assert!(out.contains("\\/\\*") && out.contains("\\/\\/"), "got: {out}");
    }

    #[test]
    fn text_label_and_ref_syntax_is_literal() {
        compiles("see @missing and <lbl> here").unwrap();
    }

    #[test]
    fn text_after_link_cannot_call_link_result() {
        compiles(r#"[x](https://example.com)("pwned")"#).unwrap();
        compiles(r#"`x`("pwned") and `y`.text"#).unwrap();
    }

    #[test]
    fn table_cell_content_cannot_break_out() {
        compiles("| a | b |\n|---|---|\n| ], panic(\"pwned\"), [ | `` ` ``#panic(\"x\") |").unwrap();
    }

    #[test]
    fn heading_text_cannot_break_out() {
        compiles("# `` `#panic(\"pwned\")` ``").unwrap();
    }

    #[test]
    fn line_start_markup_is_literal() {
        let out = md_to_typst("= not a heading");
        assert!(out.starts_with("\\="), "got: {out}");
        let out = md_to_typst("1\\. not a list");
        assert!(out.starts_with("1\\."), "got: {out}");
    }

    // ---- Link scheme allow-list (#254) ----
    // Only http, https and mailto links become `#link`; any other scheme (or
    // none) keeps the link text and drops the target.

    fn assert_link_dropped(md: &str, text: &str) {
        let out = md_to_typst(md);
        assert!(!out.contains("#link"), "link should be dropped, got: {out}");
        assert!(out.contains(text), "link text should survive, got: {out}");
        compiles(md).unwrap();
    }

    #[test]
    fn javascript_link_is_dropped() {
        assert_link_dropped("[click](javascript:alert(1)) after", "click");
    }

    #[test]
    fn data_link_is_dropped() {
        assert_link_dropped("[img](data:text/html,<script>alert(1)</script>)", "img");
    }

    #[test]
    fn mixed_case_and_padded_scheme_is_dropped() {
        assert_link_dropped("[x](JavaScript:alert(1))", "x");
        assert_link_dropped("[x](<  jAvAsCrIpT:alert(1)>)", "x");
    }

    #[test]
    fn entity_encoded_scheme_is_dropped() {
        assert_link_dropped("[x](java&#115;cript:alert(1))", "x");
    }

    #[test]
    fn autolink_with_unsafe_scheme_is_dropped() {
        let out = md_to_typst("<javascript:alert(1)>");
        assert!(!out.contains("#link"), "got: {out}");
    }

    #[test]
    fn relative_and_anchor_links_are_dropped() {
        assert_link_dropped("[rel](page.html)", "rel");
        assert_link_dropped("[anchor](#top)", "anchor");
    }

    #[test]
    fn scheme_lookalike_is_dropped() {
        assert_link_dropped("[x](httpx://example.com)", "x");
        assert_link_dropped("[x](https.evil:alert(1))", "x");
    }

    #[test]
    fn allowed_schemes_are_linked_case_insensitively() {
        let out = md_to_typst("[a](HTTPS://example.com) [b](http://example.com) [c](mailto:a@b.c)");
        assert!(out.contains("#link(\"HTTPS://example.com\")[a]"), "got: {out}");
        assert!(out.contains("#link(\"http://example.com\")[b]"), "got: {out}");
        assert!(out.contains("#link(\"mailto:a@b.c\")[c]"), "got: {out}");
    }

    #[test]
    fn email_autolink_is_a_mailto_link() {
        let out = md_to_typst("<a@b.c>");
        assert!(out.contains("#link(\"mailto:a@b.c\")"), "got: {out}");
    }

    #[test]
    fn dropped_link_nested_in_markup_leaves_no_stray_bracket() {
        let md = "**[x](javascript:1)** and [y](https://example.com)";
        compiles(md).unwrap();
        let out = md_to_typst(md);
        assert!(!out.contains("javascript"), "got: {out}");
        assert!(out.contains("#link(\"https://example.com\")[y]"), "got: {out}");
    }

    #[test]
    fn dropped_link_label_keeps_its_content_block() {
        // The label stays in a content block, so whatever markup it holds
        // ends with the link text.
        compiles("[**API**](#api)s and [_it_](page.html)x").unwrap();
        let out = md_to_typst("[**API**](#api)s");
        assert!(out.contains("#[#strong[API]]s"), "got: {out}");
    }

    // ---- Syntax highlighting must terminate (#350) ----
    // syntect 5.3.0 loops forever when two contexts `set` each other without
    // consuming input. The JavaScript grammar does this on an expression
    // followed by blanks and a `/*` comment to the end of the line, and every
    // grammar that embeds JavaScript inherits it. A hang must fail the test,
    // not stall the suite, so each document compiles on its own thread
    // against one shared deadline.

    const HIGHLIGHT_DEADLINE: std::time::Duration = std::time::Duration::from_secs(60);

    fn assert_all_compile_in_time(cases: &[(&str, &str)]) {
        let (tx, rx) = std::sync::mpsc::channel();
        for (i, (lang, body)) in cases.iter().enumerate() {
            let md = format!("````{lang}\n{body}\n````");
            let tx = tx.clone();
            // A thread stuck in a loop is left running; the test process
            // exits when the harness finishes.
            std::thread::spawn(move || {
                let _ = tx.send((i, compiles(&md)));
            });
        }
        drop(tx);

        let deadline = std::time::Instant::now() + HIGHLIGHT_DEADLINE;
        let mut done = vec![false; cases.len()];
        while done.iter().any(|d| !d) {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match rx.recv_timeout(left) {
                Ok((i, result)) => {
                    done[i] = true;
                    if let Err(e) = result {
                        panic!("{:?} failed to compile: {e}", cases[i]);
                    }
                }
                Err(_) => break,
            }
        }
        let hung: Vec<_> = cases
            .iter()
            .zip(&done)
            .filter(|(_, d)| !**d)
            .map(|(c, _)| c)
            .collect();
        assert!(hung.is_empty(), "still compiling after {HIGHLIGHT_DEADLINE:?}: {hung:?}");
    }

    #[test]
    fn javascript_block_comment_after_expression_terminates() {
        assert_all_compile_in_time(&[
            ("js", "x = 1 /* c */"),
            ("js", "a /* b */"),
            ("js", "I /*"),
            ("javascript", "x = 1 /*"),
            ("js", "a /*\n*/"),
            ("js", "  | { type: \"a\" }\n  /** x */"),
        ]);
    }

    #[test]
    fn javascript_comment_after_expression_is_still_highlighted() {
        // Recovering from the loop skips a character; the comment after it
        // must still come out as a comment, not as plain text. Run apart
        // from the harness thread so a regression fails instead of hanging.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = runs("```js\nx = 1 /* c */\n```");
            let fill = |pred: &dyn Fn(&str) -> bool| {
                r.iter().find(|run| pred(&run.text)).map(|run| run.fill.clone())
            };
            let _ = tx.send((
                fill(&|t| t.trim_start().starts_with('x')),
                fill(&|t| t.contains("/*")),
                r.iter().map(|run| run.text.clone()).collect::<Vec<_>>(),
            ));
        });
        let (code, comment, texts) = rx
            .recv_timeout(HIGHLIGHT_DEADLINE)
            .expect("still compiling after the deadline");
        let (code, comment) = (code.expect("no x run"), comment.expect("no comment run"));
        assert_ne!(code, comment, "comment drawn like code; runs: {texts:?}");
    }

    #[test]
    fn javascript_embedded_in_other_languages_terminates() {
        assert_all_compile_in_time(&[
            ("html", "<script>\nx = 1 /* c */\n</script>"),
            ("vue", "<script>\nx = 1 /* c */\n</script>"),
            ("php", "<script>\nx = 1 /* c */\n</script>"),
            ("markdown", "```js\nx = 1 /* c */\n```"),
            ("js.erb", "x = 1 /* c */"),
            ("qml", "x = 1 /* c */"),
        ]);
    }

    #[test]
    fn email_autolink_address_is_percent_encoded() {
        let out = md_to_typst("<help#desk?x@example.com>");
        assert!(
            out.contains("#link(\"mailto:help%23desk%3Fx@example.com\")"),
            "got: {out}"
        );
    }

    // ---- Link targets in the preview SVG (#350) ----

    #[test]
    fn link_target_drops_tabs_and_newlines_like_a_browser() {
        // A browser removes literal tabs and line feeds from a URL, and
        // keeps their percent escapes: the target has to match what the
        // browser would open from the original.
        for md in [
            "[docs](https://example.com/gu&#9;ide)",
            "[docs](https://exa&#9;mple.com/guide)",
            "[docs](https://example.com/gu&#10;ide)",
            "[docs](https://example.com/gu&#13;ide)",
        ] {
            let out = md_to_typst(md);
            assert!(!out.contains("%09") && !out.contains("%0A") && !out.contains("%0D"), "{md:?} gave {out:?}");
        }
        let out = md_to_typst("[docs](https://example.com/gu&#9;ide)");
        assert!(out.contains("#link(\"https://example.com/guide\")"), "got {out:?}");
        // Spaces and the rest are still encoded.
        let out = md_to_typst("[a](<https://example.com/a b\"c>)");
        assert!(out.contains("https://example.com/a%20b%22c"), "got {out:?}");
    }

    #[test]
    fn link_whose_encoding_passes_typsts_limit_keeps_its_text() {
        // Typst refuses a URL over 8,000 bytes. Encoding `"` as `%22` turns
        // 3,000 bytes into 9,000, which used to fail the whole document.
        let long = format!("[label](https://example.com/{}) after", "\"".repeat(3000));
        let out = md_to_typst(&long);
        assert!(!out.contains("#link"), "an over-long link should lose its target");
        assert!(out.contains("label") && out.contains("after"), "got {out:?}");
        compiles(&long).unwrap();
        // One that still fits keeps its link.
        let fits = format!("[label](https://example.com/{})", "\"".repeat(2000));
        assert!(md_to_typst(&fits).contains("#link("));
        compiles(&fits).unwrap();
        // The limit is on the encoded target, which is also what Typst sees
        // when no encoding is needed.
        let long_plain = format!("[label](https://example.com/{})", "a".repeat(8100));
        assert!(!md_to_typst(&long_plain).contains("#link("));
        compiles(&long_plain).unwrap();
    }

    // ---- Nested list shape (#350) ----
    // These lay the document out and read where each word lands, so they
    // check what Typst draws, not just the markup we hand it. Each word in a
    // case is unique, so its position identifies the block it belongs to.

    /// A run of text as Typst placed it, in points from the page origin.
    struct Run {
        text: String,
        x: f64,
        y: f64,
        fill: typst::visualize::Paint,
    }

    fn runs(md: &str) -> Vec<Run> {
        fn walk(
            frame: &typst::layout::Frame,
            dx: f64,
            dy: f64,
            out: &mut Vec<Run>,
        ) {
            for (pos, item) in frame.items() {
                let (x, y) = (dx + pos.x.to_pt(), dy + pos.y.to_pt());
                match item {
                    typst::layout::FrameItem::Group(group) => walk(
                        &group.frame,
                        x + group.transform.tx.to_pt(),
                        y + group.transform.ty.to_pt(),
                        out,
                    ),
                    typst::layout::FrameItem::Text(text) => {
                        out.push(Run {
                        text: text.text.to_string(),
                        x,
                        y,
                        fill: text.fill.clone(),
                    })
                    }
                    _ => {}
                }
            }
        }
        let typst = md_to_typst(md);
        let doc = crate::compile::layout(typst.clone())
            .unwrap_or_else(|e| panic!("{e}\n--- typst source ---\n{typst}"));
        assert_eq!(doc.pages.len(), 1, "typst source:\n{typst}");
        let mut out = vec![];
        walk(&doc.pages[0].frame, 0.0, 0.0, &mut out);
        out
    }

    /// Where `word` starts. Panics unless exactly one run holds it.
    fn at(runs: &[Run], word: &str) -> (f64, f64) {
        let words = |r: &Run| -> Vec<String> {
            r.text
                .split_whitespace()
                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
                .collect()
        };
        let found: Vec<&Run> = runs.iter().filter(|r| words(r).iter().any(|w| w == word)).collect();
        assert_eq!(
            found.len(),
            1,
            "{word:?} in {:?}",
            runs.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
        // A run can hold several words of one line; measure from the run's
        // start, which is where the first of them begins.
        assert_eq!(words(found[0]).first().map(String::as_str), Some(word), "{word:?} is not first in {:?}", found[0].text);
        (found[0].x, found[0].y)
    }

    /// One expectation about a case's layout.
    enum Shape {
        /// The second word's block is indented past the first's.
        Inside(&'static str, &'static str),
        /// Both words start at the same x: same item text, or an item's
        /// continuation block lined up with its text.
        Aligned(&'static str, &'static str),
        /// The second word starts the next line with list-item leading,
        /// as in a tight list.
        TightAfter(&'static str, &'static str),
        /// The second word follows with paragraph spacing, as in a loose
        /// list.
        LooseAfter(&'static str, &'static str),
    }

    const X_TOLERANCE: f64 = 0.5;

    /// Line advance of a tight and of a loose list, measured, not assumed.
    fn advances() -> (f64, f64) {
        let gap = |md: &str| {
            let r = runs(md);
            at(&r, "qq").1 - at(&r, "pp").1
        };
        let tight = gap("- pp\n- qq");
        let loose = gap("- pp\n\n- qq");
        assert!(loose - tight > 2.0, "tight {tight}, loose {loose}");
        (tight, loose)
    }

    fn assert_shape(md: &str, shapes: &[Shape]) {
        let (tight, loose) = advances();
        let r = runs(md);
        let ctx = || format!("markdown:\n{md}\n--- typst ---\n{}", md_to_typst(md));
        for shape in shapes {
            match *shape {
                Shape::Inside(outer, inner) => {
                    let (a, b) = (at(&r, outer).0, at(&r, inner).0);
                    assert!(b > a + X_TOLERANCE, "{inner} (x {b}) not inside {outer} (x {a})\n{}", ctx());
                }
                Shape::Aligned(first, second) => {
                    let (a, b) = (at(&r, first).0, at(&r, second).0);
                    assert!((a - b).abs() < X_TOLERANCE, "{second} (x {b}) not aligned with {first} (x {a})\n{}", ctx());
                }
                Shape::TightAfter(first, second) | Shape::LooseAfter(first, second) => {
                    let want = if matches!(shape, Shape::TightAfter(..)) { tight } else { loose };
                    let got = at(&r, second).1 - at(&r, first).1;
                    assert!(
                        (got - want).abs() < X_TOLERANCE,
                        "{first} -> {second} advances {got}, want {want} (tight {tight}, loose {loose})\n{}",
                        ctx()
                    );
                }
            }
        }
    }

    #[test]
    fn tight_sibling_after_a_sublist_stays_tight() {
        // Both item ends used to write a newline, so a blank line split
        // the siblings and Typst made the outer list wide.
        let md = "- alpha\n  - beta\n- gamma";
        assert!(!md_to_typst(md).contains("\n\n-"), "got: {:?}", md_to_typst(md));
        assert_shape(
            md,
            &[
                Shape::Inside("alpha", "beta"),
                Shape::Aligned("alpha", "gamma"),
                Shape::TightAfter("alpha", "beta"),
                Shape::TightAfter("beta", "gamma"),
            ],
        );
    }

    #[test]
    fn nested_item_continuation_stays_in_the_item() {
        // A second paragraph of a nested item used to start at column
        // zero, which closed both lists before it.
        assert_shape(
            "- alpha\n  - beta\n\n    betamore\n- gamma",
            &[
                Shape::Inside("alpha", "beta"),
                Shape::Aligned("beta", "betamore"),
                Shape::Aligned("alpha", "gamma"),
            ],
        );
    }

    #[test]
    fn loose_list_found_late_spaces_its_earlier_items() {
        // The first item holds only a code block, so nothing shows the list
        // is loose until the second item's paragraph; the blank line after
        // the first item is put in then.
        let md = "- ```\n  codeword\n  ```\n\n- beta\n- gamma";
        let out = md_to_typst(md);
        assert!(out.contains(")\n\n- beta\n\n- gamma"), "got: {out:?}");
        compiles(md).unwrap();
    }

    #[test]
    fn loose_list_found_late_is_spaced_in_linear_time() {
        // Many items with no paragraph before the one that shows the list is
        // loose: spacing them all must take one pass over the output, not one
        // per item. Run apart from the harness thread so a regression fails
        // instead of stalling the suite.
        const ITEMS: usize = 400_000;
        let mut md = "- # h\n".repeat(ITEMS);
        md.push_str("\n- last\n");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(md_to_typst(&md));
        });
        let out = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("still translating after the deadline");
        let mut expected = "- = h\n\n".repeat(ITEMS);
        expected.push_str("- last\n\n\n");
        assert!(out == expected, "got {} bytes, starting {:?}", out.len(), &out[..40]);
    }

    #[test]
    fn nested_item_code_block_stays_in_the_item() {
        assert_shape(
            "- alpha\n  - beta\n\n    ```\n    codeword\n    ```\n- gamma",
            &[Shape::Inside("alpha", "beta"), Shape::Aligned("beta", "codeword")],
        );
    }

    /// Nested-list shapes that must each compile and nest as the Markdown
    /// means.
    #[test]
    fn nested_list_shapes() {
        use Shape::*;
        let cases: &[(&str, &[Shape])] = &[
            // Tight, depth 3, back out to the top.
            (
                "- alpha\n  - beta\n    - gamma\n- delta",
                &[
                    Inside("alpha", "beta"),
                    Inside("beta", "gamma"),
                    Aligned("alpha", "delta"),
                    TightAfter("alpha", "beta"),
                    TightAfter("beta", "gamma"),
                    TightAfter("gamma", "delta"),
                ],
            ),
            // Tight, depth 3, back out one level.
            (
                "- alpha\n  - beta\n    - gamma\n  - delta\n- epsilon",
                &[
                    Inside("beta", "gamma"),
                    Aligned("beta", "delta"),
                    Aligned("alpha", "epsilon"),
                    TightAfter("gamma", "delta"),
                    TightAfter("delta", "epsilon"),
                ],
            ),
            // Ordered inside bullet inside ordered.
            (
                "1. alpha\n   - beta\n     1. gamma\n2. delta",
                &[
                    Inside("alpha", "beta"),
                    Inside("beta", "gamma"),
                    Aligned("alpha", "delta"),
                    TightAfter("gamma", "delta"),
                ],
            ),
            // Loose outer list: the sibling after the sublist keeps
            // paragraph spacing.
            (
                "- alpha\n\n  - beta\n\n- gamma",
                &[
                    Inside("alpha", "beta"),
                    Aligned("alpha", "gamma"),
                    LooseAfter("alpha", "beta"),
                    LooseAfter("beta", "gamma"),
                ],
            ),
            // Loose list with a tight sublist of two.
            (
                "- alpha\n\n  - beta\n  - gamma\n\n- delta",
                &[
                    Aligned("beta", "gamma"),
                    TightAfter("beta", "gamma"),
                    LooseAfter("gamma", "delta"),
                ],
            ),
            // Loose sublist inside a tight list.
            (
                "- alpha\n  - beta\n\n  - gamma\n- delta",
                &[
                    Aligned("beta", "gamma"),
                    LooseAfter("beta", "gamma"),
                    Aligned("alpha", "delta"),
                ],
            ),
            // Top-level continuation paragraph.
            (
                "- alpha\n\n  alphamore\n- beta",
                &[Aligned("alpha", "alphamore"), Aligned("alpha", "beta")],
            ),
            // Continuation at depth 3.
            (
                "- alpha\n  - beta\n    - gamma\n\n      gammamore\n- delta",
                &[
                    Inside("beta", "gamma"),
                    Aligned("gamma", "gammamore"),
                    Aligned("alpha", "delta"),
                ],
            ),
            // Fenced code in a tight item, no blank line.
            (
                "- alpha\n  ```\n  codeword\n  ```\n- beta",
                &[Aligned("alpha", "codeword"), Aligned("alpha", "beta")],
            ),
            // Fenced code at depth 3, with a language.
            (
                "- alpha\n  - beta\n    - gamma\n\n      ```js\n      codeword()\n      ```\n- delta",
                &[Aligned("gamma", "codeword"), Aligned("alpha", "delta")],
            ),
            // Hard line break in a nested item.
            (
                "- alpha\n  - beta  \n    betanext\n- gamma",
                &[Aligned("beta", "betanext"), Aligned("alpha", "gamma")],
            ),
            // Block quote in a nested item. `#quote` is inline, so the
            // quoted text starts where the item text does.
            (
                "- alpha\n  - beta\n\n    > quoteword\n- gamma",
                &[Aligned("beta", "quoteword"), Aligned("alpha", "gamma")],
            ),
            // Text after a code block in a tight item: no paragraph tags
            // in a tight list, so it arrives as bare text.
            (
                "- alpha\n  ```\n  codeword\n  ```\n  alphamore\n- beta",
                &[Aligned("alpha", "codeword"), Aligned("alpha", "alphamore"), Aligned("alpha", "beta")],
            ),
            // Inline code and strong text first on the line after a block.
            (
                "- alpha\n  - beta\n    ```\n    codeword\n    ```\n    `inl` betamore\n\n    **bold** betalast\n- gamma",
                &[
                    Aligned("beta", "codeword"),
                    Aligned("beta", "inl"),
                    Aligned("beta", "bold"),
                    Aligned("alpha", "gamma"),
                ],
            ),
            // Text after a rule in a tight item.
            (
                "- alpha\n  - beta\n    ***\n    betamore\n- gamma",
                &[Aligned("beta", "betamore"), Aligned("alpha", "gamma")],
            ),
            // Table in a nested item.
            (
                "- alpha\n  - beta\n\n    | head |\n    |---|\n    | cellword |\n- gamma",
                &[Inside("alpha", "beta"), Inside("alpha", "cellword"), Aligned("alpha", "gamma")],
            ),
            // Paragraph after the sublist, in the parent item.
            (
                "- alpha\n\n  - beta\n\n  alphamore\n- gamma",
                &[
                    Inside("alpha", "beta"),
                    Aligned("alpha", "alphamore"),
                    Aligned("alpha", "gamma"),
                ],
            ),
        ];
        // Run every case and report all that fail, not just the first.
        let failed: Vec<String> = cases
            .iter()
            .filter_map(|(md, shapes)| {
                std::panic::catch_unwind(|| assert_shape(md, shapes))
                    .err()
                    .map(|e| format!("{md:?}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default()))
            })
            .collect();
        assert!(failed.is_empty(), "{} of {} shapes wrong:\n{}", failed.len(), cases.len(), failed.join("\n\n"));
    }

    // ---- Ordered-list numbers (#350) ----

    fn has_run(runs: &[Run], text: &str) -> bool {
        runs.iter().any(|r| r.text == text)
    }

    #[test]
    fn ordered_list_starts_at_its_own_number() {
        // `5. a` used to become `+ a`, which Typst numbers from 1.
        let r = runs("5. alpha\n6. beta\n7. gamma");
        for label in ["5.", "6.", "7."] {
            assert!(has_run(&r, label), "no {label:?} in {:?}", r.iter().map(|r| &r.text).collect::<Vec<_>>());
        }
        assert!(!has_run(&r, "1."), "a list starting at 5 has no 1.");
        // The number the Markdown gives the later items does not matter:
        // CommonMark counts on from the first.
        let r = runs("3. alpha\n9. beta");
        assert!(has_run(&r, "3.") && has_run(&r, "4."), "{:?}", r.iter().map(|r| &r.text).collect::<Vec<_>>());
        // Zero is a start too, and a closing paren is the same list kind.
        assert!(has_run(&runs("0. alpha\n1. beta"), "0."));
        assert!(has_run(&runs("8) alpha\n9) beta"), "8."));
    }

    #[test]
    fn nested_ordered_list_starts_at_its_own_number() {
        let r = runs("- alpha\n\n  7. beta\n  8. gamma\n\n- delta");
        assert!(has_run(&r, "7.") && has_run(&r, "8."), "{:?}", r.iter().map(|r| &r.text).collect::<Vec<_>>());
        let r = runs("5. alpha\n   - beta\n   - gamma\n6. delta");
        assert!(has_run(&r, "5.") && has_run(&r, "6."), "{:?}", r.iter().map(|r| &r.text).collect::<Vec<_>>());
        assert_shape(
            "12. alpha\n    - beta\n13. gamma",
            &[Shape::Inside("alpha", "beta"), Shape::Aligned("alpha", "gamma")],
        );
    }

    #[test]
    fn adjacent_ordered_lists_each_number_from_their_own_start() {
        // `1.` then `1)` are two lists; Typst joins `+` items across the
        // blank line, so the second used to carry on 2, 3.
        let r = runs("1. alpha\n2. beta\n\n1) gamma\n2) delta");
        let ones = r.iter().filter(|r| r.text == "1.").count();
        let twos = r.iter().filter(|r| r.text == "2.").count();
        assert_eq!((ones, twos), (2, 2), "{:?}", r.iter().map(|r| &r.text).collect::<Vec<_>>());
        assert!(!has_run(&r, "3.") && !has_run(&r, "4."));
    }

    #[test]
    fn adjacent_tight_lists_stay_two_tight_lists() {
        // Typst joins list items across a blank line into one list and makes
        // the whole of it wide, so two tight lists in a row used to render
        // loose. Numbering alone (`1.` again) does not separate them.
        for md in [
            "1. alpha\n2. beta\n\n1) gamma\n2) delta",
            "- alpha\n- beta\n\n* gamma\n* delta",
            "- outer\n\n  1. alpha\n  2. beta\n\n  1) gamma\n  2) delta",
        ] {
            assert_shape(md, &[Shape::TightAfter("alpha", "beta"), Shape::TightAfter("gamma", "delta")]);
        }
        // Lists that are not adjacent are untouched: a paragraph between
        // them already separates them.
        assert_shape("- alpha\n- beta\n\nmiddle\n\n* gamma\n* delta", &[Shape::TightAfter("alpha", "beta")]);
    }

    // ---- Image alt text (#350) ----

    #[test]
    fn image_drops_its_alt_text_whole() {
        for md in ["![*x*](u.png)", "![`x`](u.png)", "![a **b** c](u.png)", "![a\nb  \nc](u.png)", "![[l](https://e.com)](u.png)"] {
            let out = md_to_typst(md);
            assert_eq!(out.trim(), "", "{md:?} left {out:?}");
        }
        // Text after the image, inside and outside its alt text.
        let out = md_to_typst("![a ![b](u.png) c](v.png) d");
        assert_eq!(out.trim(), "d", "got {out:?}");
        let out = md_to_typst("before ![*x*](u.png) after");
        assert_eq!(out.trim(), "before  after", "got {out:?}");
        compiles("![*x*](u.png)").unwrap();
    }

    // ---- Deep nesting (#350) ----
    // Typst refuses a document nested past about 30 lists or 60 quotes
    // ("maximum show rule depth exceeded"), and the wasm build overflows its
    // stack well before 500. Past a cap the translator stops nesting.

    #[test]
    fn deeply_nested_quotes_compile() {
        for n in [20, 100, 600] {
            compiles(&format!("{}deep", "> ".repeat(n))).unwrap_or_else(|e| panic!("{n} quotes: {}", &e[..200.min(e.len())]));
        }
    }

    #[test]
    fn deeply_nested_lists_compile() {
        for item in ["- ", "1. ", "* "] {
            for n in [20, 100, 600] {
                compiles(&format!("{}deep", item.repeat(n))).unwrap_or_else(|e| panic!("{n} x {item:?}: {}", &e[..200.min(e.len())]));
            }
        }
    }

    #[test]
    fn deeply_nested_mixed_lists_and_quotes_compile() {
        for n in [20, 100, 600] {
            for unit in ["> - ", "- > ", "> 1. ", "1. > "] {
                let md = format!("{}deep", unit.repeat(n));
                compiles(&md).unwrap_or_else(|e| panic!("{n} x {unit:?}: {}", &e[..200.min(e.len())]));
            }
        }
        // The same, one level per line, so every level has its own text.
        let mut md = String::new();
        for i in 0..80 {
            md.push_str(&"  ".repeat(i));
            md.push_str(if i % 2 == 0 { "- item\n" } else { "- > quote\n" });
        }
        compiles(&md).unwrap();
    }

    #[test]
    fn nesting_within_the_cap_is_kept() {
        let out = md_to_typst(&format!("{}deep", "> ".repeat(MAX_NESTING)));
        assert_eq!(out.matches("#quote[").count(), MAX_NESTING, "got {out:?}");
        // Every level still indents past the one before.
        assert_shape(
            "- alpha\n  - beta\n    - gamma\n      - delta\n- epsilon",
            &[Shape::Inside("alpha", "beta"), Shape::Inside("beta", "gamma"), Shape::Inside("gamma", "delta")],
        );
    }

    #[test]
    fn lists_and_quotes_share_one_nesting_cap() {
        // Typst's limit is on what is nested in what, not on each kind, so
        // the levels of both count toward MAX_NESTING. Past it, the content
        // stays and adds no level.
        let (quotes, lists) = (MAX_NESTING / 2 + 2, MAX_NESTING / 2 + 2);
        let md = format!("{}{}deep", "> ".repeat(quotes), "- ".repeat(lists));
        let out = md_to_typst(&md);
        assert_eq!(out.matches("#quote[").count(), quotes, "got {out:?}");
        let markers = out.lines().filter(|l| l.trim_start().starts_with("- ")).count();
        assert_eq!(markers, MAX_NESTING - quotes, "got {out:?}");
        assert!(out.contains("deep"), "got {out:?}");
        compiles(&md).unwrap();

        // The other way round: lists first, then quotes.
        let md = format!("{}{}deep", "- ".repeat(lists), "> ".repeat(quotes));
        let out = md_to_typst(&md);
        let markers = out.lines().filter(|l| l.trim_start().starts_with("- ")).count();
        assert_eq!(markers, lists, "got {out:?}");
        assert_eq!(out.matches("#quote[").count(), MAX_NESTING - lists, "got {out:?}");
        assert!(out.contains("deep"), "got {out:?}");
        compiles(&md).unwrap();
    }

    #[test]
    fn the_deepest_nesting_allowed_compiles_with_marked_up_content() {
        // The cap has to leave Typst room for what is inside the levels.
        let marked = "***[`c`](https://example.com) word***";
        let mut lists = String::new();
        let mut quotes = String::new();
        let mut mixed = String::new();
        for i in 0..MAX_NESTING {
            lists.push_str(&format!("{}- {marked}\n", "  ".repeat(i)));
            quotes.push_str(&format!("{}{marked}\n>\n", "> ".repeat(i + 1)));
            let lead = if i % 2 == 0 { "- " } else { "> " };
            mixed.push_str(&format!("{}{lead}{marked}\n", "  ".repeat(i)));
        }
        let table = "| h |\n|---|\n| c |\n";
        lists.push_str(&format!("{}{table}", " ".repeat(2 * MAX_NESTING)));
        quotes.push_str(&table.lines().map(|l| format!("{}{l}\n", "> ".repeat(MAX_NESTING))).collect::<String>());
        for md in [lists, quotes, mixed] {
            compiles(&md).unwrap_or_else(|e| panic!("{md}\n{e}"));
        }
        // And with ordered lists, which carry a number.
        compiles(&(0..MAX_NESTING).map(|i| format!("{}1. {marked}\n", "   ".repeat(i))).collect::<String>()).unwrap();
    }

    #[test]
    fn nothing_past_the_cap_is_dropped() {
        // Flattened, not cut off: every level's text is in the output.
        let mut md = String::new();
        for i in 0..40 {
            md.push_str(&"  ".repeat(i));
            md.push_str(&format!("- word{i}\n"));
        }
        let out = md_to_typst(&md);
        for i in 0..40 {
            assert!(out.contains(&format!("word{i}")), "word{i} missing from {out:?}");
        }
        let md: String = (0..40).map(|i| format!("{}word{i}\n", "> ".repeat(i + 1))).collect();
        let out = md_to_typst(&md);
        for i in 0..40 {
            assert!(out.contains(&format!("word{i}")), "word{i} missing from {out:?}");
        }
        compiles(&md).unwrap();
    }

    #[test]
    fn a_quote_past_the_cap_does_not_join_the_text_before_it() {
        // A tight item's text has no paragraph end, and the quote that opens
        // no level wrote its text right after it: `parentchild`.
        let quotes = "> ".repeat(MAX_NESTING - 1);
        let md = format!("{quotes}- parent\n{quotes}  > child\n");
        let out = md_to_typst(&md);
        assert!(out.contains("parent\n"), "got {out:?}");
        assert!(out.contains("child") && !out.contains("parentchild"), "got {out:?}");
        compiles(&md).unwrap();
        // Right after the marker it still shares the marker's line.
        let out = md_to_typst(&format!("{quotes}- > child\n"));
        assert!(out.contains("- child"), "got {out:?}");
    }

    #[test]
    fn markers_sharing_a_line_do_not_expand_quadratically() {
        // Each marker opens a list one level down, and every level used to
        // indent two spaces more: 100 KB became over 2.5 GB.
        let md = format!("{}x", "- ".repeat(50_000));
        let out = md_to_typst(&md);
        assert!(out.len() < md.len(), "{} bytes in, {} bytes out", md.len(), out.len());
        let md = format!("{}x", "> ".repeat(50_000));
        let out = md_to_typst(&md);
        assert!(out.len() < md.len(), "{} bytes in, {} bytes out", md.len(), out.len());
    }

    // ---- Loose lists with no paragraph (#350) ----
    // Markdown shows a list is loose by wrapping the text of its items in
    // paragraphs. An item that holds only a quote or a code block has no
    // text, so the blank line has to be found in the source.

    fn is_wide(md: &str) -> bool {
        let out = md_to_typst(md);
        out.contains("\n\n- ") || out.contains("\n\n+ ") || out.contains("\n\n1. ")
    }

    #[test]
    fn list_of_quotes_with_blank_lines_between_items_is_loose() {
        for md in [
            "- > alpha\n\n- > beta",
            "1. > alpha\n\n2. > beta",
            // The blank line falls between two of three items.
            "- > alpha\n- > beta\n\n- > gamma",
            // The blank line is inside a quote around the list.
            "> - > alpha\n>\n> - > beta",
        ] {
            assert!(is_wide(md), "{md:?} gave {:?}", md_to_typst(md));
            compiles(md).unwrap();
        }
        // Laid out, the second quote sits one loose-list gap lower than in the
        // tight list: the quote's own spacing is the same in both.
        let (tight, loose) = advances();
        let drop = |md: &str| {
            let r = runs(md);
            at(&r, "beta").1 - at(&r, "alpha").1
        };
        let extra = drop("- > alpha\n\n- > beta") - drop("- > alpha\n- > beta");
        assert!((extra - (loose - tight)).abs() < X_TOLERANCE, "extra {extra}, want {}", loose - tight);
    }

    #[test]
    fn what_html_to_markdown_writes_for_empty_items_and_labels_keeps_its_shape() {
        // Three lists, the innermost with an empty item first: no divider, and
        // `x` is an item, not code.
        let out = md_to_typst("-\n  - -\n    - x\n");
        assert!(out.contains("    - x") && !out.contains("#line") && !out.contains("#raw"), "got {out:?}");
        let out = md_to_typst("- a\n\n  -\n  - b\n");
        assert!(out.contains("- a") && out.contains("  - b") && !out.contains("=="), "got {out:?}");
        let out = md_to_typst("\\[Status]: pending\n\n[Due\n[UTC]: noon](https://example.com)\n");
        assert!(out.contains("pending") && out.contains("noon") && out.contains("#link("), "got {out:?}");
    }

    #[test]
    fn blank_lines_are_found_with_any_line_ending() {
        for end in ["\n", "\r\n", "\r"] {
            for (md, wide) in [
                ("- > alpha\n\n- > beta", true),
                ("> - > alpha\n>\n> - > beta", true),
                ("-\n\n- > beta", true),
                ("- > alpha\n- > beta", false),
                ("- ```\n  alpha\n  ```\n- > beta", false),
                ("-\n- > beta", false),
            ] {
                let md = md.replace('\n', end);
                assert_eq!(is_wide(&md), wide, "{md:?} gave {:?}", md_to_typst(&md));
            }
        }
    }

    #[test]
    fn list_of_code_blocks_with_blank_lines_between_items_is_loose() {
        for md in [
            "- ```\n  alpha\n  ```\n\n- ```\n  beta\n  ```",
            "- ```\n  alpha\n  ```\n\n- ```\n  beta\n  ```\n\n- ```\n  gamma\n  ```",
            "- alpha\n\n      indented code\n\n- beta",
            "1) ```\n   alpha\n   ```\n\n2) ```\n   beta\n   ```",
        ] {
            assert!(is_wide(md), "{md:?} gave {:?}", md_to_typst(md));
            compiles(md).unwrap();
        }
    }

    #[test]
    fn list_whose_item_has_a_blank_line_between_two_blocks_is_loose() {
        // CommonMark: a list is loose when an item directly holds two blocks
        // with a blank line between them.
        for md in [
            "- ```\n  alpha\n  ```\n\n  ```\n  beta\n  ```\n- ```\n  gamma\n  ```",
            "- > alpha\n\n  > beta\n- > gamma",
            "- > alpha\n\n  - > beta\n- > gamma",
        ] {
            assert!(is_wide(md), "{md:?} gave {:?}", md_to_typst(md));
            compiles(md).unwrap();
        }
    }

    #[test]
    fn blank_line_after_a_sublist_makes_the_outer_list_loose() {
        let md = "- > alpha\n  - > beta\n\n- > gamma";
        assert_eq!(md_to_typst(md).matches("\n\n- ").count(), 1, "{:?}", md_to_typst(md));
        compiles(md).unwrap();
    }

    #[test]
    fn a_blank_line_after_an_empty_item_makes_the_list_loose() {
        for md in ["-\n\n- > beta", "- > alpha\n-\n\n- > beta", "1.\n\n2. > beta"] {
            assert!(is_wide(md), "{md:?} gave {:?}", md_to_typst(md));
            compiles(md).unwrap();
        }
        assert!(!is_wide("-\n- > beta"));
    }

    #[test]
    fn a_gap_between_sublists_that_makes_the_list_loose_keeps_them_apart() {
        // The blank line the first item gets moves the output on, and the
        // place where the first sublist ended has to move with it.
        let out = md_to_typst("- > first\n- - > x\n\n  * > y");
        assert_eq!(out.matches("#v(0pt)").count(), 1, "got {out:?}");
    }

    #[test]
    fn list_of_quotes_or_code_with_no_blank_line_stays_tight() {
        for md in [
            "- > alpha\n- > beta",
            "- ```\n  alpha\n  ```\n- ```\n  beta\n  ```",
            "- > alpha\n  - > beta\n- > gamma",
            "- ```\n  alpha\n\n  beta\n  ```\n- ```\n  gamma\n  ```",
            "1. > alpha\n2. > beta",
        ] {
            assert!(!is_wide(md), "{md:?} gave {:?}", md_to_typst(md));
        }
    }

    #[test]
    fn blank_line_detection_agrees_with_pulldown_cmark_on_lists_of_blocks() {
        // pulldown-cmark wraps the text of a list's items in paragraphs when
        // the list is loose. Lists of quotes and code blocks have no text, so
        // add one last item with text: whether that gets a paragraph is the
        // parser's own answer for the list, and ours has to be the same.
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut rnd = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let mut seen = [0usize; 2];
        for _ in 0..3000 {
            // The list is sometimes inside a quote, which prefixes every line.
            let quote = if rnd(3) == 0 { "> " } else { "" };
            let mut lines: Vec<String> = vec![];
            for item in 0..2 + rnd(2) {
                if item > 0 && rnd(3) == 0 {
                    lines.push(String::new());
                }
                if rnd(6) == 0 {
                    lines.push("-".into());
                    continue;
                }
                for block in 0..1 + rnd(2) {
                    if block > 0 && rnd(3) == 0 {
                        lines.push(String::new());
                    }
                    let lead = if block == 0 { "- " } else { "  " };
                    match rnd(3) {
                        0 => lines.push(format!("{lead}> q")),
                        1 => {
                            lines.push(format!("{lead}```"));
                            if rnd(4) == 0 {
                                lines.push(String::new());
                            }
                            lines.push("  ```".into());
                        }
                        _ => {
                            lines.push(format!("{lead}- > n"));
                            if rnd(2) == 0 {
                                if rnd(2) == 0 {
                                    lines.push(String::new());
                                }
                                lines.push("    - > m".into());
                            }
                        }
                    }
                }
            }
            let md: String = lines
                .iter()
                .map(|l| format!("{}\n", format!("{quote}{l}").trim_end()))
                .collect();

            let with_text = format!("{md}{quote}- p\n");
            let events: Vec<Event> = Parser::new_ext(&with_text, Options::empty()).collect();
            let loose_by_parser = events
                .windows(2)
                .any(|w| matches!((&w[0], &w[1]), (Event::Start(Tag::Paragraph), Event::Text(t)) if &**t == "p"));

            let mut blanks = BlankLines::default();
            let mut loose = false;
            for (event, range) in Parser::new_ext(&md, Options::empty()).into_offset_iter() {
                let lists_open = blanks.open.iter().filter(|o| matches!(o, Open::List(_))).count();
                // What the event shows is about the innermost list open
                // before it: the outer one when that is the only one.
                if blanks.observe(&md, &event, &range) && lists_open == 1 {
                    loose = true;
                }
            }
            assert_eq!(loose, loose_by_parser, "markdown:\n{md}");
            seen[loose as usize] += 1;
        }
        assert!(seen[0] > 300 && seen[1] > 300, "the cases should cover both: {seen:?}");
    }
}
