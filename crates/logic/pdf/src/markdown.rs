use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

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
pub(crate) fn md_to_typst(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, opts);

    let mut out = String::new();
    let mut list_stack: Vec<ListKind> = vec![];
    let mut in_table_header = false;
    let mut code_block: Option<CodeBlock> = None;
    let mut in_image = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                out.push('\n');
                out.push_str(&"=".repeat(level as usize));
                out.push(' ');
            }
            Event::End(TagEnd::Heading(_)) => out.push_str("\n\n"),

            Event::Start(Tag::Paragraph) => {}
            Event::End(TagEnd::Paragraph) => out.push_str("\n\n"),

            Event::Start(Tag::Emphasis) => out.push('_'),
            Event::End(TagEnd::Emphasis) => out.push('_'),

            Event::Start(Tag::Strong) => out.push('*'),
            Event::End(TagEnd::Strong) => out.push('*'),

            Event::Code(s) => {
                out.push_str("#raw(");
                out.push_str(&typst_str(&s));
                out.push_str(", block: false)");
            }

            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_string()
                    }
                    pulldown_cmark::CodeBlockKind::Indented => String::new(),
                };
                code_block = Some(CodeBlock {
                    lang,
                    text: String::new(),
                });
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(block) = code_block.take() {
                    // pulldown-cmark keeps the trailing newline of the last
                    // line; a block-level raw renders it as an empty line.
                    let text = block.text.strip_suffix('\n').unwrap_or(&block.text);
                    out.push_str("\n#raw(");
                    out.push_str(&typst_str(text));
                    out.push_str(", block: true");
                    if !block.lang.is_empty() {
                        out.push_str(", lang: ");
                        out.push_str(&typst_str(&block.lang));
                    }
                    out.push_str(")\n\n");
                }
            }

            Event::Start(Tag::List(start)) => {
                list_stack.push(match start {
                    Some(_) => ListKind::Ordered,
                    None => ListKind::Bullet,
                });
            }
            Event::End(TagEnd::List(_)) => {
                list_stack.pop();
                out.push('\n');
            }
            Event::Start(Tag::Item) => {
                let marker = match list_stack.last() {
                    Some(ListKind::Bullet) => "- ",
                    Some(ListKind::Ordered) => "+ ",
                    None => "- ",
                };
                out.push_str(marker);
            }
            Event::End(TagEnd::Item) => out.push('\n'),

            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) => {
                // A dropped link still wraps its label in a content block, so
                // markup inside it stays bounded (`#[*API*]s`, not `*API*s`).
                match link_target(link_type, &dest_url) {
                    Some(target) => {
                        out.push_str("#link(");
                        out.push_str(&typst_str(&target));
                        out.push_str(")[");
                    }
                    None => out.push_str("#["),
                }
            }
            Event::End(TagEnd::Link) => out.push(']'),

            Event::Start(Tag::BlockQuote(_)) => out.push_str("#quote[\n"),
            Event::End(TagEnd::BlockQuote(_)) => out.push_str("\n]\n\n"),

            Event::Rule => out.push_str("\n#line(length: 100%)\n\n"),

            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push_str(" \\\n"),

            Event::Text(s) => {
                if in_image {
                    // suppress alt text — images are dropped in v1
                } else if let Some(block) = code_block.as_mut() {
                    block.text.push_str(&s);
                } else {
                    out.push_str(&escape_typst(&s));
                }
            }

            // v1 explicit no-ops:
            Event::Html(_) | Event::InlineHtml(_) => {}
            Event::Start(Tag::Image { .. }) => {
                in_image = true;
            }
            Event::End(TagEnd::Image) => {
                in_image = false;
            }
            Event::TaskListMarker(_) => {}
            Event::FootnoteReference(_) => {}
            Event::Start(Tag::FootnoteDefinition(_)) => {}
            Event::End(TagEnd::FootnoteDefinition) => {}
            Event::Start(Tag::Strikethrough) | Event::End(TagEnd::Strikethrough) => {}

            // GFM tables:
            Event::Start(Tag::Table(alignments)) => {
                out.push_str(&format!("\n#table(columns: {},\n", alignments.len()));
            }
            Event::End(TagEnd::Table) => {
                out.push_str(")\n\n");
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
                    out.push_str("[*");
                } else {
                    out.push('[');
                }
            }
            Event::End(TagEnd::TableCell) => {
                if in_table_header {
                    out.push_str("*], ");
                } else {
                    out.push_str("], ");
                }
            }

            _ => {} // other event variants are no-ops in v1
        }
    }

    out
}

enum ListKind {
    Bullet,
    Ordered,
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
    if link_type == LinkType::Email {
        return Some(format!("mailto:{}", percent_encode_address(url)));
    }
    let (scheme, _) = url.split_once(':')?;
    ALLOWED_LINK_SCHEMES
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
        .then(|| url.to_string())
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
        assert!(out.contains("*bold*"));
        assert!(out.contains("_italic_"));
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
        assert!(out.contains("+ one"));
        assert!(out.contains("+ two"));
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
        assert!(
            !out.contains("sunset photo"),
            "alt text should not leak, got: {}",
            out
        );
    }

    #[test]
    fn code_block_preserves_typst_chars() {
        let out = md_to_typst("```rust\nlet x = arr[0];\nlet h = #1;\n```");
        assert!(
            out.contains("arr[0]"),
            "expected literal '[' in code, got: {}",
            out
        );
        assert!(
            out.contains("#1"),
            "expected literal '#' in code, got: {}",
            out
        );
        assert!(
            !out.contains("\\["),
            "did not expect escaped '[' in code, got: {}",
            out
        );
        assert!(
            !out.contains("\\#"),
            "did not expect escaped '#' in code, got: {}",
            out
        );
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
        // Without a block around the label, `*API*s` leaves the closing `*`
        // between letters and Typst rejects the unclosed strong delimiter.
        compiles("[**API**](#api)s and [_it_](page.html)x").unwrap();
        let out = md_to_typst("[**API**](#api)s");
        assert!(out.contains("#[*API*]s"), "got: {out}");
    }

    #[test]
    fn email_autolink_address_is_percent_encoded() {
        let out = md_to_typst("<help#desk?x@example.com>");
        assert!(
            out.contains("#link(\"mailto:help%23desk%3Fx@example.com\")"),
            "got: {out}"
        );
    }

    // ---- Whole outputs, as develop translates them ----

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
            ("*i* **b** ~~s~~", "_i_ *b* s\n\n"),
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
            ("5. a\n6. b", "+ a\n+ b\n\n"),
            ("- a\n\n- b", "- a\n\n\n- b\n\n\n\n"),
            ("- [x] done", "- done\n\n"),
        ]);
    }

    // Kept from develop: a list inside a tight item starts on the item's line,
    // so Typst shows its marker as text. After it, the outer marker returns.
    #[test]
    fn nested_lists_translate_exactly() {
        assert_translates(&[
            ("- a\n  1. b\n- c", "- a+ b\n\n\n- c\n\n"),
            ("1. a\n   - b\n2. c", "+ a- b\n\n\n+ c\n\n"),
        ]);
    }

    #[test]
    fn tables_bold_their_header_cells_only() {
        assert_translates(&[(
            "| a | b | c |\n|---|:-:|--:|\n| 1 | 2 | 3 |\n\n| d |\n|---|\n| 4 |",
            "\n#table(columns: 3,\n[*a*], [*b*], [*c*], [1], [2], [3], )\n\n\n#table(columns: 1,\n[*d*], [4], )\n\n",
        )]);
    }

    // Kept from develop: an image drops its text, but not the marks or code in
    // its alt text, nor what follows an image inside that alt text.
    #[test]
    fn images_and_html_translate_exactly() {
        assert_translates(&[
            ("a ![alt](u.png) b", "a  b\n\n"),
            ("![*x*](u.png)", "__\n\n"),
            ("![`x`](u.png)", "#raw(\"x\", block: false)\n\n"),
            ("![a ![b](u.png) c](v.png) d", " c d\n\n"),
            ("a <b>x</b>", "a x\n\n"),
            ("<div>\nx\n</div>", ""),
        ]);
    }

    #[test]
    fn every_ascii_punctuation_but_quotes_is_escaped() {
        assert_eq!(
            escape_typst("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ aZ9é"),
            "\\!\"\\#\\$\\%\\&'\\(\\)\\*\\+\\,\\-\\.\\/\\:\\;\\<\\=\\>\\?\\@\\[\\\\\\]\\^\\_\\`\\{\\|\\}\\~ aZ9é"
        );
    }

    #[test]
    fn string_literals_escape_quotes_backslashes_and_controls() {
        assert_eq!(
            typst_str("a\\b\"c\nd\re\tf\u{1}g\u{7f}h\u{85}é'#"),
            "\"a\\\\b\\\"c\\nd\\re\\tf\\u{1}g\\u{7f}h\\u{85}é'#\""
        );
    }

    #[test]
    fn email_addresses_keep_only_unreserved_characters_and_the_at() {
        assert_eq!(
            percent_encode_address("Az09-._~@ +!é#?%"),
            "Az09-._~@%20%2B%21%C3%A9%23%3F%25"
        );
    }

    #[test]
    fn link_targets_are_trimmed_and_kept_as_written() {
        assert_eq!(
            md_to_typst("[a](< MailTo:b@c.d >)"),
            "#link(\"MailTo:b@c.d\")[a]\n\n"
        );
    }
}
