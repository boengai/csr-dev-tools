//! Deep nesting and marks that never close: neither may trap or take
//! quadratic time (issue #618). These are `main`'s tests of the `markdown`
//! wasm package (its #626), run against `logic-markdown`: both must read
//! these inputs the same way.
//!
//! A trap in the wasm module is not a conversion error: it leaves the stack
//! pointer broken, so every later call on the page fails until a reload. Here
//! the same recursion overflows the native stack, which aborts the whole test
//! process, so a test that returns is a test that did not trap.

#[cfg(test)]
mod main_bounds_cases {
    use logic_markdown::{html_to_markdown, markdown_to_html};

    /// Runs `run`. A scan that went quadratic would not come back, so the cases
    /// are not timed (`Instant::now` is disallowed here: it panics on wasm32).
    fn within_limit<T>(_what: &str, run: impl FnOnce() -> T) -> T {
        run()
    }

    /// A call after the deep one still works: the module is not left broken.
    fn still_works() {
        assert_eq!(markdown_to_html("**ok**"), "<p><strong>ok</strong></p>\n");
        assert_eq!(html_to_markdown("<h1>ok</h1>"), "# ok\n");
    }

    fn count(haystack: &str, needle: &str) -> usize {
        haystack.matches(needle).count()
    }

    // ---- md -> html: quotes -----------------------------------------------------

    #[test]
    fn quotes_nest_256_deep_and_no_deeper() {
        for levels in [255, 256, 257] {
            let html = markdown_to_html(&format!("{}x", "> ".repeat(levels)));
            assert_eq!(count(&html, "<blockquote>"), levels.min(256), "{levels}");
            assert_eq!(count(&html, "</blockquote>"), levels.min(256), "{levels}");
            assert!(html.contains('x'), "{levels}");
        }
    }

    #[test]
    fn a_quote_past_the_limit_is_text_not_dropped() {
        let html = markdown_to_html(&format!("{}x", "> ".repeat(258)));
        assert_eq!(count(&html, "<blockquote>"), 256);
        assert!(html.contains("<p>&gt; &gt; x</p>"), "{html}");
    }

    #[test]
    fn deep_quotes_do_not_trap() {
        for levels in [4_000, 100_000] {
            let html = within_limit("quotes", || {
                markdown_to_html(&format!("{}x", "> ".repeat(levels)))
            });
            assert_eq!(count(&html, "<blockquote>"), 256, "{levels}");
            assert!(html.contains('x'), "{levels}");
            still_works();
        }
    }

    #[test]
    fn deep_quotes_on_separate_lines_do_not_trap() {
        let md = format!("{}x", "> ".repeat(100_000).replace("> ", ">\n> "));
        let html = within_limit("quotes on lines", || markdown_to_html(&md));
        assert!(html.contains('x'));
        still_works();
    }

    // ---- md -> html: inline marks ------------------------------------------------

    #[test]
    fn deep_links_do_not_trap() {
        let md = format!("{}a{}", "[".repeat(20_000), "](u)".repeat(20_000));
        let html = within_limit("links", || markdown_to_html(&md));
        assert_eq!(count(&html, "<a href"), 256);
        assert!(html.contains('a'));
        still_works();
    }

    #[test]
    fn links_nest_256_deep_and_no_deeper() {
        for levels in [255, 256, 257] {
            let md = format!("{}a{}", "[".repeat(levels), "](u)".repeat(levels));
            let html = markdown_to_html(&md);
            assert_eq!(count(&html, "<a href"), levels.min(256), "{levels}");
        }
    }

    #[test]
    fn deep_autolinks_and_marks_do_not_trap() {
        // An autolink around a strong around an emphasis, over and over.
        let open = "<http://a/**_";
        let md = format!("{}x", open.repeat(10_000));
        within_limit("autolinks", || markdown_to_html(&md));
        // A link around a strong, over and over.
        let md = format!("{}a{}", "[**".repeat(10_000), "**](u)".repeat(10_000));
        let html = within_limit("link and strong", || markdown_to_html(&md));
        assert!(count(&html, "<a href") <= 256);
        still_works();
    }

    #[test]
    fn an_autolink_past_the_depth_limit_is_text() {
        // 256 links are open, so the autolink in the innermost is read as text.
        // An autolink cannot hold another, so it is only in a link that it can be
        // the one that goes past the limit.
        for levels in [255, 256, 257] {
            let md = format!("{}<http://x/>{}", "[".repeat(levels), "](u)".repeat(levels));
            let html = markdown_to_html(&md);
            let links = (levels + 1).min(256);
            assert_eq!(count(&html, "<a href"), links, "{levels}: {html:.80}");
            assert_eq!(
                html.contains("&lt;http://x/&gt;"),
                levels >= 256,
                "{levels}"
            );
        }
    }

    // ---- md -> html: marks that never close -------------------------------------

    fn unclosed(name: &str, unit: &str, tail: &str) {
        for n in [30_000, 100_000] {
            let md = format!("{}{tail}", unit.repeat(n));
            let html = within_limit(name, || markdown_to_html(&md));
            assert!(html.starts_with("<p>"), "{name} {n}");
        }
        still_works();
    }

    #[test]
    fn unclosed_brackets_are_read_in_linear_time() {
        unclosed("[", "[", "");
    }

    #[test]
    fn unclosed_links_are_read_in_linear_time() {
        unclosed("[a](", "[a](", "");
    }

    #[test]
    fn unclosed_images_are_read_in_linear_time() {
        unclosed("![", "![", "");
        unclosed("![a](", "![a](", "");
    }

    #[test]
    fn unclosed_angle_brackets_are_read_in_linear_time() {
        unclosed("<", "<", "");
        unclosed("<a@b ", "<a@b ", "");
        unclosed("<http://", "<http://", "");
    }

    #[test]
    fn unclosed_backtick_runs_are_read_in_linear_time() {
        for n in [30_000, 100_000] {
            let md = format!("a{}", "`".repeat(n));
            let html = within_limit("backticks", || markdown_to_html(&md));
            assert_eq!(html, format!("<p>a{}</p>\n", "`".repeat(n)));
        }
        unclosed("`a", "`a", "");
        unclosed("``a`", "``a`", "");
        still_works();
    }

    #[test]
    fn runs_of_spaces_are_read_in_linear_time() {
        for n in [30_000, 100_000] {
            let md = format!("a{}b", " ".repeat(n));
            let html = within_limit("spaces", || markdown_to_html(&md));
            assert_eq!(html, format!("<p>a{}b</p>\n", " ".repeat(n)));
        }
        // A run of spaces that does end a line is still a break.
        assert_eq!(markdown_to_html("a   \nb"), "<p>a<br />\nb</p>\n");
        still_works();
    }

    #[test]
    fn unclosed_emphasis_marks_are_read_in_linear_time() {
        unclosed("**", "**a ", "");
        unclosed("~~", "~~ a ", "");
        unclosed("_", "_ a ", "");
        unclosed("mixed", "*_~~`[<", "");
    }

    #[test]
    fn a_link_after_a_few_unclosed_brackets_is_still_a_link() {
        let html = markdown_to_html(&format!("{}[a](b)", "[".repeat(100)));
        assert!(html.contains("<a href=\"b\">a</a>"), "{html}");
    }

    #[test]
    fn a_long_code_span_still_closes() {
        let ticks = "`".repeat(5_000);
        let md = format!("x {ticks}a{ticks}");
        assert_eq!(markdown_to_html(&md), "<p>x <code>a</code></p>\n");
    }

    // ---- html -> md --------------------------------------------------------------

    fn html_deep(name: &str, open: &str) {
        for n in [4_000, 100_000] {
            let md = within_limit(name, || html_to_markdown(&format!("{}x", open.repeat(n))));
            assert!(md.contains('x'), "{name} {n}: {md:.40}");
            still_works();
        }
    }

    /// For the elements that keep only some of what is in them (a table reads the
    /// cells of its rows and nothing else).
    fn html_deep_no_trap(name: &str, open: &str) {
        for n in [4_000, 100_000] {
            within_limit(name, || html_to_markdown(&format!("{}x", open.repeat(n))));
            still_works();
        }
    }

    #[test]
    fn deep_blockquotes_do_not_trap() {
        html_deep("blockquote", "<blockquote>");
    }

    #[test]
    fn deep_divs_do_not_trap() {
        html_deep("div", "<div>");
    }

    #[test]
    fn deep_bold_does_not_trap() {
        html_deep("b", "<b>");
    }

    #[test]
    fn deep_lists_do_not_trap() {
        for n in [2_000, 100_000] {
            let md = within_limit("ul li", || {
                html_to_markdown(&format!("{}x", "<ul><li>".repeat(n)))
            });
            assert!(md.contains('x'), "{n}");
            still_works();
        }
    }

    #[test]
    fn deep_tables_and_links_do_not_trap() {
        html_deep("a", "<a href=\"u\">");
        html_deep_no_trap("table", "<table><tr><td>");
        html_deep("td", "<td>");
        html_deep("pre", "<pre><code>");
    }

    #[test]
    fn elements_nest_256_deep_and_no_deeper() {
        for levels in [255, 256, 257] {
            let md = html_to_markdown(&format!(
                "{}x{}",
                "<b>".repeat(levels),
                "</b>".repeat(levels)
            ));
            assert_eq!(count(&md, "**"), levels.min(256) * 2, "{levels}");
            assert!(md.contains('x'), "{levels}");
        }
    }

    #[test]
    fn what_follows_an_element_that_was_left_out_is_still_in_the_right_place() {
        // 300 open, 300 closed: the 44 deepest are left out and the first 44
        // closing tags are theirs, so the `<p>` is a sibling of the outermost div.
        let html = format!("{}x{}<p>y</p>", "<div>".repeat(300), "</div>".repeat(300));
        let md = html_to_markdown(&html);
        assert_eq!(md, "x\n\ny\n");
        // Nothing is dropped: the text between the deep tags is read too.
        let html = format!(
            "{}a{}b{}c",
            "<div>".repeat(300),
            "</div>".repeat(40),
            "</div>".repeat(300)
        );
        assert_eq!(html_to_markdown(&html), "abc\n");
    }

    #[test]
    fn a_closing_tag_ends_the_left_out_element_of_its_name() {
        // The list is left out, and its `<li>` is never closed. `</ul>` ends both;
        // `</blockquote>` is the quote's, not theirs, so `after` is outside it.
        let html = format!(
            "<blockquote>{}<ul><li>x</ul></blockquote>after",
            "<div>".repeat(300)
        );
        let md = html_to_markdown(&html);
        assert!(md.contains('x'), "{md}");
        let after = md.lines().find(|l| l.contains("after")).expect("after");
        assert!(!after.starts_with('>'), "{md}");
        // A closing tag that is not for any left-out element goes to the parser:
        // here it ends the quote, and the 300 divs with it.
        let html = format!(
            "<blockquote>{}x</blockquote>after<ul><li>y</li></ul>",
            "<div>".repeat(300)
        );
        let md = html_to_markdown(&html);
        let after = md.lines().find(|l| l.contains("after")).expect("after");
        assert!(!after.starts_with('>'), "{md}");
        assert!(md.contains("- y"), "{md}");
    }

    #[test]
    fn closing_tags_of_other_names_are_read_in_linear_time() {
        // 100,000 left-out divs, then closing tags that are none of theirs.
        let html = format!("{}x{}", "<div>".repeat(100_000), "</span>".repeat(100_000));
        let md = within_limit("closing tags", || html_to_markdown(&html));
        assert!(md.contains('x'));
        still_works();
    }

    #[test]
    fn hidden_elements_stay_hidden_past_the_depth_limit() {
        let hidden = "<script>alert(1)</script><style>x{color:red}</style>\
                      <noscript>nojs</noscript>";
        for levels in [10, 255, 256, 300, 5_000] {
            let html = format!(
                "{}a{hidden}<SCRIPT>x</Script >b{}",
                "<div>".repeat(levels),
                "</div>".repeat(levels)
            );
            let md = html_to_markdown(&html);
            assert_eq!(md, "ab\n", "{levels}");
        }
        // Past the limit what is in the element is raw text: a `<` and a closing
        // tag of another name are not read as tags.
        let html = format!(
            "{}a<script>if (a < b) {{ x = \"</p>\"; }}</script>b",
            "<div>".repeat(300)
        );
        assert_eq!(html_to_markdown(&html), "ab\n");
        // A hidden element that is never closed hides the rest, as it does when
        // it is not deep.
        let html = format!("{}a<script>b", "<div>".repeat(300));
        assert_eq!(html_to_markdown(&html), "a\n");
        let html = format!("{}a<style>b{}", "<div>".repeat(300), "</div>".repeat(300));
        assert_eq!(html_to_markdown(&html), "a\n");
        still_works();
    }

    #[test]
    fn unclosed_tags_are_read_in_linear_time() {
        for (name, unit) in [
            ("<", "<"),
            ("< ", "< "),
            ("<a ", "<a "),
            ("<a b=\"", "<a b=\""),
            ("</", "</"),
            ("<!--", "<!--"),
            ("&", "&"),
            ("<p>&", "<p>&"),
        ] {
            for n in [30_000, 100_000] {
                within_limit(name, || html_to_markdown(&format!("{}x", unit.repeat(n))));
            }
        }
        still_works();
    }

    #[test]
    fn a_document_of_many_siblings_is_not_deeper() {
        let html = "<b>x</b>".repeat(100_000);
        let md = within_limit("siblings", || html_to_markdown(&html));
        assert_eq!(md, format!("{}\n", "**x**".repeat(100_000)));
    }
}
