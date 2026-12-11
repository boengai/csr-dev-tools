use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};

use std::ops::Range;

use blank_lines::BlankLines;
use escape::{escape_typst, link_target, typst_str};
#[cfg(test)]
use out::MAX_NESTING;
use out::{ListKind, Out};

mod blank_lines;
mod escape;
mod out;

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
///
/// No user text is ever placed in Typst code mode unquoted, and code spans no
/// longer use backtick delimiters, so no delimiter in user text can close them.
///
/// Link safety: a link becomes `#link(..)` only when its scheme is `http`,
/// `https` or `mailto` (see [`link_target`]). Any other scheme, such as
/// `javascript:` or `data:`, and scheme-less (relative or `#anchor`) targets
/// keep only the link text, so they never reach the PDF's URI actions or the
/// preview SVG's `<a href>`.
pub(crate) fn md_to_typst(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let mut translator = Translator::default();
    for (event, range) in Parser::new_ext(md, opts).into_offset_iter() {
        translator.event(md, event, &range);
    }
    translator.out.into_source()
}

/// The Typst source so far, and what the open Markdown tags change about it.
#[derive(Default)]
struct Translator {
    out: Out,
    /// Finds the blank lines that make a list loose, which the events do not
    /// show for items that hold no text.
    blanks: BlankLines,
    /// Item and block-quote nesting, innermost last: a paragraph directly in
    /// an item is what makes its list loose.
    parents: Vec<Parent>,
    in_table_header: bool,
    code_block: Option<CodeBlock>,
    /// Whether each open block quote added a Typst level, outermost first.
    quotes: Vec<bool>,
    /// Images are dropped with everything inside their alt text, which can
    /// hold marks, code, line breaks and further images.
    image_depth: usize,
}

#[derive(PartialEq)]
enum Parent {
    Item,
    Quote,
}

impl Translator {
    // Raw HTML and task-list markers are dropped. The parser's options leave
    // footnotes and math off, so their events never arrive.
    fn event(&mut self, md: &str, event: Event<'_>, range: &Range<usize>) {
        if self.image_depth > 0 {
            match event {
                Event::Start(Tag::Image { .. }) => self.image_depth += 1,
                Event::End(TagEnd::Image) => self.image_depth -= 1,
                _ => {}
            }
            return;
        }
        if self.blanks.observe(md, &event, range) {
            self.out.mark_loose();
        }
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.text(&text),
            Event::Code(code) => self.inline_code(&code),
            Event::Rule => {
                self.out.open_block(true);
                self.out.put("#line(length: 100%)");
                self.out.end_line("\n\n");
            }
            Event::SoftBreak => self.out.put(" "),
            Event::HardBreak => {
                self.out.put(" \\");
                self.out.end_line("\n");
            }
            _ => {}
        }
    }

    // A table row and struck-through text open with nothing.
    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.out.open_block(true);
                self.out.put(&"=".repeat(level as usize));
                self.out.put(" ");
            }
            Tag::Paragraph => {
                if self.parents.last() == Some(&Parent::Item) {
                    self.out.mark_loose();
                }
            }
            // Function calls, not `_`/`*` markup: Typst only closes those at
            // a word boundary, so `*API*s` would leave the strong text
            // unclosed and fail the document.
            Tag::Emphasis => self.out.put("#emph["),
            Tag::Strong => self.out.put("#strong["),
            Tag::CodeBlock(kind) => self.code_block = Some(CodeBlock::open(&kind)),
            Tag::List(first_number) => self.out.open_list(
                match first_number {
                    Some(_) => ListKind::Ordered,
                    None => ListKind::Bullet,
                },
                first_number,
            ),
            Tag::Item => {
                self.out.open_item();
                self.parents.push(Parent::Item);
            }
            Tag::Link {
                link_type,
                dest_url,
                ..
            } => self.open_link(link_type, &dest_url),
            Tag::BlockQuote(_) => {
                // Past the cap a quote adds no level: its content stays in
                // the quote or list around it.
                let nested = self.out.open_quote();
                // Also when it adds no level: its text must not run on from
                // the text of a tight item.
                self.out.open_block(false);
                if nested {
                    self.out.put("#quote[");
                    self.out.end_line("\n");
                }
                self.quotes.push(nested);
                self.parents.push(Parent::Quote);
            }
            Tag::Image { .. } => self.image_depth = 1,
            Tag::Table(alignments) => self.open_table(alignments.len()),
            Tag::TableHead => self.in_table_header = true,
            Tag::TableCell => self.out.put(if self.in_table_header { "[*" } else { "[" }),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) | TagEnd::Paragraph => self.out.end_line("\n\n"),
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Link => self.out.put("]"),
            TagEnd::CodeBlock => self.close_code_block(),
            TagEnd::List(_) => self.out.close_list(),
            TagEnd::Item => {
                self.parents.pop();
                self.out.close_item();
            }
            TagEnd::BlockQuote(_) => {
                self.parents.pop();
                if self.quotes.pop() == Some(true) {
                    self.out.close_quote();
                    self.out.end_line("\n");
                    self.out.put("]");
                    self.out.end_line("\n\n");
                }
            }
            TagEnd::Table => {
                self.out.put(")");
                self.out.end_line("\n\n");
            }
            TagEnd::TableHead => self.in_table_header = false,
            TagEnd::TableCell => {
                self.out
                    .put(if self.in_table_header { "*], " } else { "], " });
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        match self.code_block.as_mut() {
            Some(block) => block.text.push_str(text),
            None => self.out.put(&escape_typst(text)),
        }
    }

    fn inline_code(&mut self, code: &str) {
        self.out.put("#raw(");
        self.out.put(&typst_str(code));
        self.out.put(", block: false)");
    }

    fn close_code_block(&mut self) {
        let Some(block) = self.code_block.take() else {
            return;
        };
        // pulldown-cmark keeps the trailing newline of the last line; a
        // block-level raw renders it as an empty line.
        let text = block.text.strip_suffix('\n').unwrap_or(&block.text);
        self.out.open_block(true);
        self.out.put("#raw(");
        self.out.put(&typst_str(text));
        self.out.put(", block: true");
        if !block.lang.is_empty() {
            self.out.put(", lang: ");
            self.out.put(&typst_str(&block.lang));
        }
        self.out.put(")");
        self.out.end_line("\n\n");
    }

    fn open_link(&mut self, link_type: LinkType, dest_url: &str) {
        // A dropped link still wraps its label in a content block, so markup
        // inside it stays bounded by the link text.
        match link_target(link_type, dest_url) {
            Some(target) => {
                self.out.put("#link(");
                self.out.put(&typst_str(&target));
                self.out.put(")[");
            }
            None => self.out.put("#["),
        }
    }

    fn open_table(&mut self, columns: usize) {
        self.out.open_block(true);
        self.out.put("#table(columns: ");
        self.out.put(&columns.to_string());
        self.out.put(",");
        self.out.end_line("\n");
    }
}

struct CodeBlock {
    lang: String,
    text: String,
}

impl CodeBlock {
    fn open(kind: &CodeBlockKind<'_>) -> Self {
        let lang = match kind {
            CodeBlockKind::Fenced(info) => info.split_whitespace().next().unwrap_or("").to_string(),
            CodeBlockKind::Indented => String::new(),
        };
        Self {
            lang,
            text: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use typst::layout::{Frame, FrameItem};
    use typst::visualize::Paint;

    use self::Shape::{Aligned, Inside, LooseAfter, TightAfter};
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
        let out = md_to_typst("- parent\n  - child\n- next");
        assert!(out.contains("- parent\n  - child\n"), "got: {out}");
        assert!(out.contains("- next"), "got: {out}");
        compiles("- parent\n  - child\n    1. deep\n- next").unwrap();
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
        assert!(out.contains('!'));
        assert!(!out.contains("<span>"));
    }

    #[test]
    fn image_dropped() {
        let out = md_to_typst("![sunset photo](url.png)");
        assert!(!out.contains("url.png"));
        assert!(
            !out.contains("sunset photo"),
            "alt text should not leak, got: {out}"
        );
    }

    #[test]
    fn code_block_preserves_typst_chars() {
        let out = md_to_typst("```rust\nlet x = arr[0];\nlet h = #1;\n```");
        assert!(
            out.contains("arr[0]"),
            "expected literal '[' in code, got: {out}"
        );
        assert!(
            out.contains("#1"),
            "expected literal '#' in code, got: {out}"
        );
        assert!(
            !out.contains("\\["),
            "did not expect escaped '[' in code, got: {out}"
        );
        assert!(
            !out.contains("\\#"),
            "did not expect escaped '#' in code, got: {out}"
        );
    }

    #[test]
    fn task_list_is_plain_bullet_no_double_marker() {
        let out = md_to_typst("- [ ] todo\n- [x] done");
        assert!(out.contains("- todo"), "got: {out}");
        assert!(out.contains("- done"), "got: {out}");
        assert!(!out.contains("- - "), "double-marker bug detected: {out}");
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
        assert!(out.contains("#table(columns: 2"), "got: {out}");
        assert!(out.contains("[*a*]"));
        assert!(out.contains("[1]"));
        assert!(out.contains("[2]"));
    }

    // ---- Typst injection / break-out regression tests ----
    // Each payload tries to escape into Typst code mode and call
    // `panic("pwned")`. If the escape works, compilation fails with a panic
    // diagnostic; when the translator is safe, the document compiles.

    /// `line(0)`, `line(1)`, … `line(count - 1)`, one after another.
    fn lines_of(count: usize, line: impl Fn(usize) -> String) -> String {
        (0..count).fold(String::new(), |mut all, i| {
            all.push_str(&line(i));
            all
        })
    }

    fn compiles(md: &str) -> Result<(), String> {
        let typst = md_to_typst(md);
        crate::compile::compile(&typst)
            .map(|_| ())
            .map_err(|e| format!("{e}\n--- typst source ---\n{typst}"))
    }

    #[test]
    fn link_dest_quote_cannot_break_out() {
        compiles(r#"[x](https://a"+panic("pwned")+")"#).unwrap();
    }

    #[test]
    fn link_dest_trailing_backslash_cannot_break_out() {
        compiles(r"[x](<https://a\\>) and more").unwrap();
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
        assert!(
            out.contains("\\/\\*") && out.contains("\\/\\/"),
            "got: {out}"
        );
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
        compiles("| a | b |\n|---|---|\n| ], panic(\"pwned\"), [ | `` ` ``#panic(\"x\") |")
            .unwrap();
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
        assert!(
            out.contains("#link(\"HTTPS://example.com\")[a]"),
            "got: {out}"
        );
        assert!(
            out.contains("#link(\"http://example.com\")[b]"),
            "got: {out}"
        );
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
        assert!(
            out.contains("#link(\"https://example.com\")[y]"),
            "got: {out}"
        );
    }

    #[test]
    fn dropped_link_label_keeps_its_content_block() {
        // The label stays in a content block, so whatever markup it holds
        // ends with the link text.
        compiles("[**API**](#api)s and [_it_](page.html)x").unwrap();
        let out = md_to_typst("[**API**](#api)s");
        assert!(out.contains("#[#strong[API]]s"), "got: {out}");
    }

    #[test]
    fn email_autolink_address_is_percent_encoded() {
        let out = md_to_typst("<help#desk?x@example.com>");
        assert!(
            out.contains("#link(\"mailto:help%23desk%3Fx@example.com\")"),
            "got: {out}"
        );
    }

    // ---- Syntax highlighting must terminate (#350) ----
    // syntect 5.3.0 loops forever when two contexts `set` each other without
    // consuming input. The JavaScript grammar does this on an expression
    // followed by blanks and a `/*` comment to the end of the line, and every
    // grammar that embeds JavaScript inherits it. A hang must fail the test,
    // not stall the suite, so each document compiles on its own thread
    // against one shared deadline.

    const HIGHLIGHT_DEADLINE: Duration = Duration::from_secs(60);

    #[expect(
        clippy::disallowed_methods,
        reason = "a host test: a thread per case and a wall-clock deadline"
    )]
    fn assert_all_compile_in_time(cases: &[(&str, &str)]) {
        let (tx, rx) = mpsc::channel();
        for (i, (lang, body)) in cases.iter().enumerate() {
            let md = format!("````{lang}\n{body}\n````");
            let tx = tx.clone();
            // A thread stuck in a loop is left running; the test process
            // exits when the harness finishes.
            thread::spawn(move || tx.send((i, compiles(&md))).ok());
        }
        drop(tx);

        let deadline = Instant::now() + HIGHLIGHT_DEADLINE;
        let mut done = vec![false; cases.len()];
        while done.iter().any(|d| !d) {
            let left = deadline.saturating_duration_since(Instant::now());
            let Ok((i, result)) = rx.recv_timeout(left) else {
                break;
            };
            done[i] = true;
            if let Err(e) = result {
                panic!("{:?} failed to compile: {e}", cases[i]);
            }
        }
        let hung: Vec<_> = cases
            .iter()
            .zip(&done)
            .filter(|(_, d)| !**d)
            .map(|(c, _)| c)
            .collect();
        assert!(
            hung.is_empty(),
            "still compiling after {HIGHLIGHT_DEADLINE:?}: {hung:?}"
        );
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
    #[expect(
        clippy::disallowed_methods,
        reason = "a host test: the layout runs on its own thread, against a deadline"
    )]
    fn javascript_comment_after_expression_is_still_highlighted() {
        // Recovering from the loop skips a character; the comment after it
        // must still come out as a comment, not as plain text. Run apart
        // from the harness thread so a regression fails instead of hanging.
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let r = runs("```js\nx = 1 /* c */\n```");
            let fill = |pred: &dyn Fn(&str) -> bool| {
                r.iter()
                    .find(|run| pred(&run.text))
                    .map(|run| run.fill.clone())
            };
            tx.send((
                fill(&|t| t.trim_start().starts_with('x')),
                fill(&|t| t.contains("/*")),
                r.iter().map(|run| run.text.clone()).collect::<Vec<_>>(),
            ))
            .ok()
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

    // ---- Nested list shape (#350) ----
    // These lay the document out and read where each word lands, so they
    // check what Typst draws, not just the markup we hand it. Each word in a
    // case is unique, so its position identifies the block it belongs to.

    /// A run of text as Typst placed it, in points from the page origin.
    struct Run {
        text: String,
        x: f64,
        y: f64,
        fill: Paint,
    }

    fn walk(frame: &Frame, dx: f64, dy: f64, out: &mut Vec<Run>) {
        for (pos, item) in frame.items() {
            let (x, y) = (dx + pos.x.to_pt(), dy + pos.y.to_pt());
            match item {
                FrameItem::Group(group) => walk(
                    &group.frame,
                    x + group.transform.tx.to_pt(),
                    y + group.transform.ty.to_pt(),
                    out,
                ),
                FrameItem::Text(text) => out.push(Run {
                    text: text.text.to_string(),
                    x,
                    y,
                    fill: text.fill.clone(),
                }),
                _ => {}
            }
        }
    }

    fn runs(md: &str) -> Vec<Run> {
        let typst = md_to_typst(md);
        let doc = crate::compile::layout(&typst)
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
        let found: Vec<&Run> = runs
            .iter()
            .filter(|r| words(r).iter().any(|w| w == word))
            .collect();
        assert_eq!(
            found.len(),
            1,
            "{word:?} in {:?}",
            runs.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
        // A run can hold several words of one line; measure from the run's
        // start, which is where the first of them begins.
        assert_eq!(
            words(found[0]).first().map(String::as_str),
            Some(word),
            "{word:?} is not first in {:?}",
            found[0].text
        );
        (found[0].x, found[0].y)
    }

    /// One expectation about a case's layout.
    enum Shape {
        /// The second word's block is indented past the first's.
        Inside(&'static str, &'static str),
        /// Both words start at the same x: same item text, or an item's
        /// continuation block lined up with its text.
        Aligned(&'static str, &'static str),
        /// The second word starts the next line with a list item's leading, as
        /// in a tight list.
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
                    assert!(
                        b > a + X_TOLERANCE,
                        "{inner} (x {b}) not inside {outer} (x {a})\n{}",
                        ctx()
                    );
                }
                Shape::Aligned(first, second) => {
                    let (a, b) = (at(&r, first).0, at(&r, second).0);
                    assert!(
                        (a - b).abs() < X_TOLERANCE,
                        "{second} (x {b}) not aligned with {first} (x {a})\n{}",
                        ctx()
                    );
                }
                Shape::TightAfter(first, second) | Shape::LooseAfter(first, second) => {
                    let want = if matches!(shape, Shape::TightAfter(..)) {
                        tight
                    } else {
                        loose
                    };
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
        // Both item ends used to write a newline, so a blank line split the
        // siblings and Typst made the outer list wide.
        let md = "- alpha\n  - beta\n- gamma";
        assert!(
            !md_to_typst(md).contains("\n\n-"),
            "got: {:?}",
            md_to_typst(md)
        );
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
        // A second paragraph of a nested item used to start at column zero,
        // which closed both lists before it.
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
    fn a_block_after_a_blank_line_still_shares_the_marker_line_of_a_loose_list() {
        // The raw HTML block writes nothing, so the quote is the first thing
        // in its item; the blank line before it shows the list is loose and
        // is put in after the first item, which moves the marker.
        for (md, opener) in [
            ("- # h\n- <div>\n\n  > q", "- #quote["),
            ("- # h\n- <div>\n\n  ```\n  c\n  ```", "- #raw("),
        ] {
            let out = md_to_typst(md);
            assert!(out.contains(opener), "{md:?} gave: {out:?}");
            compiles(md).unwrap();
        }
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
    #[expect(
        clippy::disallowed_methods,
        reason = "a host test: the translation runs on its own thread, against a deadline"
    )]
    fn loose_list_found_late_is_spaced_in_linear_time() {
        // Many items with no paragraph before the one that shows the list is
        // loose: spacing them all must take one pass over the output, not one
        // per item. Run apart from the harness thread so a regression fails
        // instead of stalling the suite.
        const ITEMS: usize = 400_000;
        let mut md = "- # h\n".repeat(ITEMS);
        md.push_str("\n- last\n");
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || tx.send(md_to_typst(&md)).ok());
        let out = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("still translating after the deadline");
        let mut expected = "- = h\n\n".repeat(ITEMS);
        expected.push_str("- last\n\n\n");
        assert!(
            out == expected,
            "got {} bytes, starting {:?}",
            out.len(),
            out.get(..40)
        );
    }

    #[test]
    fn nested_item_code_block_stays_in_the_item() {
        assert_shape(
            "- alpha\n  - beta\n\n    ```\n    codeword\n    ```\n- gamma",
            &[
                Shape::Inside("alpha", "beta"),
                Shape::Aligned("beta", "codeword"),
            ],
        );
    }

    /// Nested-list shapes that must each compile and nest as the Markdown
    /// means.
    const NESTED_LIST_SHAPES: &[(&str, &[Shape])] = &[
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
        // Loose outer list: the sibling after the sublist keeps paragraph
        // spacing.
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
        // Block quote in a nested item. `#quote` is inline, so the quoted
        // text starts where the item text does.
        (
            "- alpha\n  - beta\n\n    > quoteword\n- gamma",
            &[Aligned("beta", "quoteword"), Aligned("alpha", "gamma")],
        ),
        // Text after a code block in a tight item: no paragraph tags in a
        // tight list, so it arrives as bare text.
        (
            "- alpha\n  ```\n  codeword\n  ```\n  alphamore\n- beta",
            &[
                Aligned("alpha", "codeword"),
                Aligned("alpha", "alphamore"),
                Aligned("alpha", "beta"),
            ],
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
            &[
                Inside("alpha", "beta"),
                Inside("alpha", "cellword"),
                Aligned("alpha", "gamma"),
            ],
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

    #[test]
    fn nested_list_shapes() {
        // Run every case and report all that fail, not just the first.
        let failed: Vec<String> = NESTED_LIST_SHAPES
            .iter()
            .filter_map(|(md, shapes)| {
                std::panic::catch_unwind(|| assert_shape(md, shapes))
                    .err()
                    .map(|e| {
                        let message = e.downcast_ref::<String>().cloned().unwrap_or_default();
                        format!("{md:?}: {message}")
                    })
            })
            .collect();
        assert!(
            failed.is_empty(),
            "{} of {} shapes wrong:\n{}",
            failed.len(),
            NESTED_LIST_SHAPES.len(),
            failed.join("\n\n")
        );
    }

    // ---- Whole outputs ----

    fn assert_translates(cases: &[(&str, &str)]) {
        for (md, typst) in cases {
            assert_eq!(md_to_typst(md), *typst, "for {md:?}");
        }
    }

    #[test]
    fn blocks_translate_exactly() {
        assert_translates(&[
            ("# a", "\n= a\n\n"),
            ("###### a", "\n====== a\n\n"),
            ("a\n\nb", "a\n\nb\n\n"),
            ("> q", "#quote[\nq\n\n\n]\n\n"),
            ("a\n\n---", "a\n\n\n#line(length: 100%)\n\n"),
        ]);
    }

    #[test]
    fn code_blocks_translate_exactly() {
        assert_translates(&[
            (
                "~~~rust ignore\nfn f() {}\n\n~~~",
                "\n#raw(\"fn f() {}\\n\", block: true, lang: \"rust\")\n\n",
            ),
            ("~~~\n~~~", "\n#raw(\"\", block: true)\n\n"),
            (
                "    a\n    b\n\nc",
                "\n#raw(\"a\\nb\", block: true)\n\nc\n\n",
            ),
        ]);
    }

    #[test]
    fn inline_marks_and_breaks_translate_exactly() {
        assert_translates(&[
            ("*i* **b** ~~s~~", "#emph[i] #strong[b] s\n\n"),
            ("a\nb", "a b\n\n"),
            ("a  \nb", "a \\\nb\n\n"),
            ("~x\"y~ is gone", "x\"y is gone\n\n"),
            ("`x\"y`", "#raw(\"x\\\"y\", block: false)\n\n"),
            (
                "[a](https://e.com) [b](c.html)",
                "#link(\"https://e.com\")[a] #[b]\n\n",
            ),
        ]);
    }

    #[test]
    fn lists_translate_exactly() {
        assert_translates(&[
            ("- a\n- b", "- a\n- b\n\n"),
            ("5. a\n6. b", "5. a\n+ b\n\n"),
            ("- a\n\n- b", "- a\n\n- b\n\n\n"),
            ("- [x] done", "- done\n\n"),
        ]);
    }

    // A nested list starts on its own line, one level in, and a tight list
    // stays tight around it (#350).
    #[test]
    fn nested_lists_translate_exactly() {
        assert_translates(&[
            ("- a\n  1. b\n- c", "- a\n  1. b\n- c\n\n"),
            ("1. a\n   - b\n2. c", "1. a\n  - b\n+ c\n\n"),
            ("- a\n  - b\n    - c\n- d", "- a\n  - b\n    - c\n- d\n\n"),
            ("- a\n  - b\n\n  - c\n- d", "- a\n  - b\n\n  - c\n- d\n\n"),
        ]);
    }

    // Every line of an item's blocks is indented to the item, a block that
    // starts an item shares the marker's line, and a list shown loose late
    // gets its blank lines back (#350).
    #[test]
    fn list_items_keep_their_blocks_exactly() {
        assert_translates(&[
            ("- a\n\n  b\n- c", "- a\n\n  b\n\n- c\n\n\n"),
            (
                "- # h\n- > q\n- ---\n- x  \n  y",
                "- = h\n- #quote[\n  q\n\n\n  ]\n\n\n#line(length: 100%)\n\n- x \\\n  y\n\n",
            ),
            (
                "- a\n  ```js\n  x\n  ```\n  b\n- c",
                "- a\n  #raw(\"x\", block: true, lang: \"js\")\n\n  b\n- c\n\n",
            ),
            (
                "- | h |\n  |---|\n  | c |\n- d",
                "- #table(columns: 1,\n  [*h*], [c], )\n- d\n\n",
            ),
            (
                "- ```\n  x\n  ```\n\n- b\n- c",
                "- #raw(\"x\", block: true)\n\n- b\n\n- c\n\n\n",
            ),
        ]);
    }

    #[test]
    fn tables_bold_their_header_cells_only() {
        assert_translates(&[(
            "| a | b | c |\n|---|:-:|--:|\n| 1 | 2 | 3 |\n\n| d |\n|---|\n| 4 |",
            "\n#table(columns: 3,\n[*a*], [*b*], [*c*], [1], [2], [3], )\n\n\n#table(columns: 1,\n[*d*], [4], )\n\n",
        )]);
    }

    // An image drops its alt text whole, marks, code and inner images included
    // (#350).
    #[test]
    fn images_and_html_translate_exactly() {
        assert_translates(&[
            ("a ![alt](u.png) b", "a  b\n\n"),
            ("![*x*](u.png)", "\n\n"),
            ("![`x`](u.png)", "\n\n"),
            ("![a ![b](u.png) c](v.png) d", " d\n\n"),
            ("a <b>x</b>", "a x\n\n"),
            ("<div>\nx\n</div>", ""),
        ]);
    }

    #[test]
    fn link_targets_are_trimmed_and_kept_as_written() {
        assert_eq!(
            md_to_typst("[a](< MailTo:b@c.d >)"),
            "#link(\"MailTo:b@c.d\")[a]\n\n"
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
            assert!(
                !out.contains("%09") && !out.contains("%0A") && !out.contains("%0D"),
                "{md:?} gave {out:?}"
            );
        }
        let out = md_to_typst("[docs](https://example.com/gu&#9;ide)");
        assert!(
            out.contains("#link(\"https://example.com/guide\")"),
            "got {out:?}"
        );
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
        assert!(
            !out.contains("#link"),
            "an over-long link should lose its target"
        );
        assert!(
            out.contains("label") && out.contains("after"),
            "got {out:?}"
        );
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

    // ---- Ordered-list numbers (#350) ----

    fn has_run(runs: &[Run], text: &str) -> bool {
        runs.iter().any(|r| r.text == text)
    }

    #[test]
    fn ordered_list_starts_at_its_own_number() {
        // `5. a` used to become `+ a`, which Typst numbers from 1.
        let r = runs("5. alpha\n6. beta\n7. gamma");
        for label in ["5.", "6.", "7."] {
            assert!(
                has_run(&r, label),
                "no {label:?} in {:?}",
                r.iter().map(|r| &r.text).collect::<Vec<_>>()
            );
        }
        assert!(!has_run(&r, "1."), "a list starting at 5 has no 1.");
        // The number the Markdown gives the later items does not matter:
        // CommonMark counts on from the first.
        let r = runs("3. alpha\n9. beta");
        assert!(
            has_run(&r, "3.") && has_run(&r, "4."),
            "{:?}",
            r.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
        // Zero is a start too, and a closing paren is the same list kind.
        assert!(has_run(&runs("0. alpha\n1. beta"), "0."));
        assert!(has_run(&runs("8) alpha\n9) beta"), "8."));
    }

    #[test]
    fn nested_ordered_list_starts_at_its_own_number() {
        let r = runs("- alpha\n\n  7. beta\n  8. gamma\n\n- delta");
        assert!(
            has_run(&r, "7.") && has_run(&r, "8."),
            "{:?}",
            r.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
        let r = runs("5. alpha\n   - beta\n   - gamma\n6. delta");
        assert!(
            has_run(&r, "5.") && has_run(&r, "6."),
            "{:?}",
            r.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
        assert_shape(
            "12. alpha\n    - beta\n13. gamma",
            &[
                Shape::Inside("alpha", "beta"),
                Shape::Aligned("alpha", "gamma"),
            ],
        );
    }

    #[test]
    fn adjacent_ordered_lists_each_number_from_their_own_start() {
        // `1.` then `1)` are two lists; Typst joins `+` items across the
        // blank line, so the second used to carry on 2, 3.
        let r = runs("1. alpha\n2. beta\n\n1) gamma\n2) delta");
        let ones = r.iter().filter(|r| r.text == "1.").count();
        let twos = r.iter().filter(|r| r.text == "2.").count();
        assert_eq!(
            (ones, twos),
            (2, 2),
            "{:?}",
            r.iter().map(|r| &r.text).collect::<Vec<_>>()
        );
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
            assert_shape(
                md,
                &[
                    Shape::TightAfter("alpha", "beta"),
                    Shape::TightAfter("gamma", "delta"),
                ],
            );
        }
        // Lists that are not adjacent are untouched: a paragraph between
        // them already separates them.
        assert_shape(
            "- alpha\n- beta\n\nmiddle\n\n* gamma\n* delta",
            &[Shape::TightAfter("alpha", "beta")],
        );
    }

    // ---- Image alt text (#350) ----

    #[test]
    fn image_drops_its_alt_text_whole() {
        for md in [
            "![*x*](u.png)",
            "![`x`](u.png)",
            "![a **b** c](u.png)",
            "![a\nb  \nc](u.png)",
            "![[l](https://e.com)](u.png)",
        ] {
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
            compiles(&format!("{}deep", "> ".repeat(n))).unwrap_or_else(|e| {
                panic!("{n} quotes: {}", e.chars().take(200).collect::<String>())
            });
        }
    }

    #[test]
    fn deeply_nested_lists_compile() {
        for item in ["- ", "1. ", "* "] {
            for n in [20, 100, 600] {
                compiles(&format!("{}deep", item.repeat(n))).unwrap_or_else(|e| {
                    panic!(
                        "{n} x {item:?}: {}",
                        e.chars().take(200).collect::<String>()
                    )
                });
            }
        }
    }

    #[test]
    fn deeply_nested_mixed_lists_and_quotes_compile() {
        for n in [20, 100, 600] {
            for unit in ["> - ", "- > ", "> 1. ", "1. > "] {
                let md = format!("{}deep", unit.repeat(n));
                compiles(&md).unwrap_or_else(|e| {
                    panic!(
                        "{n} x {unit:?}: {}",
                        e.chars().take(200).collect::<String>()
                    )
                });
            }
        }
        // The same, one level per line, so every level has its own text.
        let mut md = String::new();
        for i in 0..80 {
            md.push_str(&"  ".repeat(i));
            md.push_str(if i % 2 == 0 {
                "- item\n"
            } else {
                "- > quote\n"
            });
        }
        compiles(&md).unwrap();
    }

    #[test]
    fn nesting_within_the_cap_is_kept() {
        let out = md_to_typst(&format!("{}deep", "> ".repeat(MAX_NESTING)));
        assert_eq!(out.matches("#quote[").count(), MAX_NESTING, "got {out:?}");
        let out = md_to_typst(&format!("{}deep", "> ".repeat(MAX_NESTING + 1)));
        assert_eq!(out.matches("#quote[").count(), MAX_NESTING, "got {out:?}");
        // Every level still indents past the one before.
        assert_shape(
            "- alpha\n  - beta\n    - gamma\n      - delta\n- epsilon",
            &[
                Shape::Inside("alpha", "beta"),
                Shape::Inside("beta", "gamma"),
                Shape::Inside("gamma", "delta"),
            ],
        );
    }

    #[test]
    fn a_closed_quote_or_list_gives_its_level_back() {
        // The next nesting starts from the top again, so all MAX_NESTING of
        // its levels are written, whatever came before it.
        let chain = format!("{}deep", "- ".repeat(MAX_NESTING));
        let markers = |out: &str| {
            out.lines()
                .filter(|l| l.trim_start().starts_with("- "))
                .count()
        };
        let out = md_to_typst(&format!("> q\n\n{chain}"));
        assert_eq!(markers(&out), MAX_NESTING, "got {out:?}");
        let out = md_to_typst(&format!("- a\n\ntext\n\n{chain}"));
        assert_eq!(markers(&out), MAX_NESTING + 1, "got {out:?}");
    }

    #[test]
    fn a_rule_in_an_item_counts_for_the_blank_lines_around_it() {
        // No item holds any text, so only the blank lines between its blocks
        // show the list is loose: after the rule, and before it.
        for md in [
            "- ***\n\n  ```\n  a\n  ```\n- ```\n  b\n  ```",
            "- ```\n  a\n  ```\n\n  ***\n- ```\n  b\n  ```",
        ] {
            let out = md_to_typst(md);
            assert!(out.contains(")\n\n- #raw(\"b\""), "{md:?} gave {out:?}");
            compiles(md).unwrap();
        }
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
        let markers = out
            .lines()
            .filter(|l| l.trim_start().starts_with("- "))
            .count();
        assert_eq!(markers, MAX_NESTING - quotes, "got {out:?}");
        assert!(out.contains("deep"), "got {out:?}");
        compiles(&md).unwrap();

        // The other way round: lists first, then quotes.
        let md = format!("{}{}deep", "- ".repeat(lists), "> ".repeat(quotes));
        let out = md_to_typst(&md);
        let markers = out
            .lines()
            .filter(|l| l.trim_start().starts_with("- "))
            .count();
        assert_eq!(markers, lists, "got {out:?}");
        assert_eq!(
            out.matches("#quote[").count(),
            MAX_NESTING - lists,
            "got {out:?}"
        );
        assert!(out.contains("deep"), "got {out:?}");
        compiles(&md).unwrap();
    }

    #[test]
    fn the_deepest_nesting_allowed_compiles_with_marked_up_content() {
        // The cap has to leave Typst room for what is inside the levels.
        let marked = "***[`c`](https://example.com) word***";
        let table = "| h |\n|---|\n| c |\n";
        let table_lines: Vec<&str> = table.lines().collect();
        let lists = lines_of(MAX_NESTING, |i| format!("{}- {marked}\n", "  ".repeat(i)))
            + &format!("{}{table}", " ".repeat(2 * MAX_NESTING));
        let quotes = lines_of(MAX_NESTING, |i| {
            format!("{}{marked}\n>\n", "> ".repeat(i + 1))
        }) + &lines_of(table_lines.len(), |i| {
            format!("{}{}\n", "> ".repeat(MAX_NESTING), table_lines[i])
        });
        let mixed = lines_of(MAX_NESTING, |i| {
            let lead = if i % 2 == 0 { "- " } else { "> " };
            format!("{}{lead}{marked}\n", "  ".repeat(i))
        });
        for md in [lists, quotes, mixed] {
            compiles(&md).unwrap_or_else(|e| panic!("{md}\n{e}"));
        }
        // And with ordered lists, which carry a number.
        compiles(&lines_of(MAX_NESTING, |i| {
            format!("{}1. {marked}\n", "   ".repeat(i))
        }))
        .unwrap();
    }

    #[test]
    fn nothing_past_the_cap_is_dropped() {
        // Flattened, not cut off: every level's text is in the output.
        let md = lines_of(40, |i| format!("{}- word{i}\n", "  ".repeat(i)));
        let out = md_to_typst(&md);
        for i in 0..40 {
            assert!(
                out.contains(&format!("word{i}")),
                "word{i} missing from {out:?}"
            );
        }
        let md = lines_of(40, |i| format!("{}word{i}\n", "> ".repeat(i + 1)));
        let out = md_to_typst(&md);
        for i in 0..40 {
            assert!(
                out.contains(&format!("word{i}")),
                "word{i} missing from {out:?}"
            );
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
        assert!(
            out.contains("child") && !out.contains("parentchild"),
            "got {out:?}"
        );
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
        assert!(
            out.len() < md.len(),
            "{} bytes in, {} bytes out",
            md.len(),
            out.len()
        );
        let md = format!("{}x", "> ".repeat(50_000));
        let out = md_to_typst(&md);
        assert!(
            out.len() < md.len(),
            "{} bytes in, {} bytes out",
            md.len(),
            out.len()
        );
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
        assert!(
            (extra - (loose - tight)).abs() < X_TOLERANCE,
            "extra {extra}, want {}",
            loose - tight
        );
    }

    #[test]
    fn what_html_to_markdown_writes_for_empty_items_and_labels_keeps_its_shape() {
        // Three lists, the innermost with an empty item first: no divider, and
        // `x` is an item, not code.
        let out = md_to_typst("-\n  - -\n    - x\n");
        assert!(
            out.contains("    - x") && !out.contains("#line") && !out.contains("#raw"),
            "got {out:?}"
        );
        let out = md_to_typst("- a\n\n  -\n  - b\n");
        assert!(
            out.contains("- a") && out.contains("  - b") && !out.contains("=="),
            "got {out:?}"
        );
        let out = md_to_typst("\\[Status]: pending\n\n[Due\n[UTC]: noon](https://example.com)\n");
        assert!(
            out.contains("pending") && out.contains("noon") && out.contains("#link("),
            "got {out:?}"
        );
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
        assert_eq!(
            md_to_typst(md).matches("\n\n- ").count(),
            1,
            "{:?}",
            md_to_typst(md)
        );
        compiles(md).unwrap();
    }

    #[test]
    fn a_blank_line_after_an_empty_item_makes_the_list_loose() {
        for md in [
            "-\n\n- > beta",
            "- > alpha\n-\n\n- > beta",
            "1.\n\n2. > beta",
        ] {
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
}
