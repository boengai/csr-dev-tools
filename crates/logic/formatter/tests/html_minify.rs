//! `html::minify`, compared on its whole output. What is pinned here is what
//! React shows on `main`, after the fixes for #322.

#[cfg(test)]
mod minify_cases {
    use logic_formatter::html::minify;

    #[test]
    fn minify_removes_whitespace_between_tags_and_collapses_the_rest() {
        assert_eq!(
            minify("<div>\n  <p>hello</p>\n</div>"),
            "<div><p>hello</p></div>"
        );
        assert_eq!(
            minify("  <p>\u{a0}a\t\n b\u{2028}</p> > < x "),
            "<p> a b </p> >< x"
        );
        assert_eq!(minify("a > b < c"), "a > b < c");
    }

    #[test]
    fn minify_collapses_the_whitespace_inside_a_tag_and_its_quotes() {
        assert_eq!(
            minify("<div class=\"foo bar\"  data-x=\"hello\">\n  <p>hi</p>\n</div>"),
            "<div class=\"foo bar\" data-x=\"hello\"><p>hi</p></div>"
        );
        assert_eq!(minify("<a   t='x   > <  y'  >"), "<a t='x >< y' >");
    }

    #[test]
    fn minify_keeps_self_closing_tags() {
        assert_eq!(
            minify("<div>\n  <br />\n  <img src=\"test.png\" />\n</div>"),
            "<div><br /><img src=\"test.png\" /></div>"
        );
    }

    #[test]
    fn minify_removes_comments() {
        assert_eq!(
            minify("<div><!-- comment --><p>hi</p></div>"),
            "<div><p>hi</p></div>"
        );
        assert_eq!(minify("a<!--x-->b<!---->c<!-->d"), "abcd");
        assert_eq!(minify("a<!-- x"), "a<!-- x");
        assert_eq!(minify("a --> <!-- x -->b"), "a --> b");
        // Comments go in one pass, so removing one does not make another.
        assert_eq!(minify("<!<!--x-->-- y -->z"), "<!-- y -->z");
    }

    // A placeholder does not start with `<`, so a space beside a kept block stays.
    #[test]
    fn minify_keeps_the_whitespace_inside_pre_script_style_and_code() {
        assert_eq!(
            minify("<div>\n  <pre>\n    code here\n  </pre>\n</div>"),
            "<div> <pre>\n    code here\n  </pre> </div>"
        );
        assert_eq!(
            minify("<div>\n  <script>\n    const x = 1;\n  </script>\n</div>"),
            "<div> <script>\n    const x = 1;\n  </script> </div>"
        );
        assert_eq!(
            minify("<div>\n  <style>\n    .foo { color: red; }\n  </style>\n</div>"),
            "<div> <style>\n    .foo { color: red; }\n  </style> </div>"
        );
        assert_eq!(
            minify("<div>\n  <code>  spaced  text  </code>\n</div>"),
            "<div> <code>  spaced  text  </code> </div>"
        );
    }

    #[test]
    fn minify_keeps_every_block_and_the_comments_inside_one() {
        assert_eq!(
            minify("<PRE a='  '> <!--  c -->  </Pre>  <pre>  d  </pre> <!--  e -->"),
            "<PRE a='  '> <!--  c -->  </Pre> <pre>  d  </pre>"
        );
    }

    #[test]
    fn minify_collapses_a_block_that_is_not_whole() {
        assert_eq!(minify("<pre>  a   b"), "<pre> a b");
        assert_eq!(minify("a  </pre>  b"), "a </pre> b");
        // Nothing closes the opening tag after the stray closing one.
        assert_eq!(minify("</pre>  <pre a  b"), "</pre><pre a b");
    }

    #[test]
    fn minify_ends_a_block_at_the_first_closing_tag() {
        assert_eq!(
            minify("<pre> a </pre><pre>  b  </pre>"),
            "<pre> a </pre><pre>  b  </pre>"
        );
        // The inner opening tag is part of the block, and starts none of its own.
        assert_eq!(
            minify("<pre><pre>  a  </pre>  b   </pre>"),
            "<pre><pre>  a  </pre> b </pre>"
        );
    }

    // An opening tag is read by its whole name.
    #[test]
    fn minify_starts_no_block_at_a_longer_tag_name() {
        assert_eq!(
            minify("<preview>  a  </preview>  <pre>  b  </pre>"),
            "<preview> a </preview> <pre>  b  </pre>"
        );
        assert_eq!(
            minify("<prefix>  a  </prefix><pre>  b  </pre>"),
            "<prefix> a </prefix><pre>  b  </pre>"
        );
        assert_eq!(minify("<codex>  a  </codex>"), "<codex> a </codex>");
    }

    // The outermost block wins, and the one inside it stays whole.
    #[test]
    fn minify_keeps_a_block_nested_in_another_whole() {
        assert_eq!(
            minify("<code><pre> a </pre></code>"),
            "<code><pre> a </pre></code>"
        );
        assert_eq!(
            minify("<pre> <code> a </code> </pre>"),
            "<pre> <code> a </code> </pre>"
        );
        assert_eq!(
            minify("<div>  <pre>  <code>  x  </code>  </pre>  </div>"),
            "<div> <pre>  <code>  x  </code>  </pre> </div>"
        );
        assert_eq!(
            minify("<script> <style> a </style> </script>"),
            "<script> <style> a </style> </script>"
        );
    }

    #[test]
    fn minify_leaves_a_placeholder_typed_into_the_input_alone() {
        assert_eq!(
            minify("\0PRESERVE_0\0 <pre>x</pre>"),
            "\0PRESERVE_0\0 <pre>x</pre>"
        );
        assert_eq!(
            minify("a  b \0PRESERVE_0\0 <pre> x </pre>"),
            "a b \0PRESERVE_0\0 <pre> x </pre>"
        );
        assert_eq!(
            minify("\0PRESERVE_0\0<pre> a </pre>"),
            "\0PRESERVE_0\0<pre> a </pre>"
        );
    }

    #[test]
    fn minify_returns_nothing_for_blank_input() {
        assert_eq!(minify(""), "");
        assert_eq!(minify("  \n "), "");
    }

    // From here on, each test has input on which the minifier trapped or never
    // returned while its logic was in the wasm crate.

    #[test]
    fn minify_keeps_a_block_that_follows_a_stray_closing_tag() {
        for tag in ["pre", "script", "style", "code"] {
            let input = format!("</{tag}>  <{tag}>  a   b  </{tag}>  c   d");
            let expected = format!("</{tag}> <{tag}>  a   b  </{tag}> c d");
            assert_eq!(minify(&input), expected);
        }
        assert_eq!(
            minify("some text </pre>    <pre>  a  </pre>"),
            "some text </pre> <pre>  a  </pre>"
        );
        assert_eq!(minify("</pre><pre>"), "</pre><pre>");
        assert_eq!(minify("</pre><pre> a   </pre>"), "</pre><pre> a   </pre>");
        assert_eq!(minify("</code>  <code>  x"), "</code><code> x");
    }

    // There is no `pre` block here: the stray `</pre>` ends where `<pre>` starts,
    // and nothing closes that one. Only the `script` block is kept.
    #[test]
    fn minify_makes_no_block_of_a_stray_closing_tag_and_the_opening_tag_after_it() {
        assert_eq!(
            minify("<script></pre><pre></script>"),
            "<script></pre><pre></script>"
        );
    }

    // Before the split, the earlier `</pre>` made the minifier trap. The twenty `İ`
    // are each a byte longer in lowercase, more than the block's length, so offsets
    // from a fully lowercased copy miss both tags and find them again on every retry.
    #[test]
    fn minify_takes_a_block_once_after_many_characters_that_grow_in_lowercase() {
        let grown = "\u{130}".repeat(20);
        let long = "y".repeat(100_000);
        let input = format!("<!-- </pre> --><h1>{grown}</h1><pre>  a  </pre><p>{long}   z</p>");
        let expected = format!("<h1>{grown}</h1><pre>  a  </pre><p>{long} z</p>");
        assert_eq!(minify(&input), expected);
    }

    // `İ` is longer in lowercase, and the Kelvin sign and `Ⱥ` change length too.
    // Before the split, the offsets of a fully lowercased copy were used on the
    // original: after these, the minifier took out a shifted block, trapped or
    // never returned.
    #[test]
    fn minify_keeps_a_block_after_a_character_that_changes_length_in_lowercase() {
        for input in [
            "\u{130}<pre>  a  </pre>",
            "\u{212a}<pre>  </pre>",
            "\u{212a}\u{212a}\u{212a}\u{212a}abcdefgh<pre>xxxx  </pre>",
            "\u{212a}<pre>  a  </pre>",
        ] {
            assert_eq!(minify(input), input);
        }
        assert_eq!(
            minify("\u{130}\u{130} <div>  x  </div> <code>  a  </code>"),
            "\u{130}\u{130} <div> x </div> <code>  a  </code>"
        );
        // No block opens here: its tag has no `>`.
        assert_eq!(
            minify("\u{23a}</pre><PRE\n</pre>="),
            "\u{23a}</pre><PRE </pre>="
        );
        assert_eq!(
            minify("\u{130}<pre>  a  </pre>  z   !"),
            "\u{130}<pre>  a  </pre> z !"
        );
        let grown = "\u{130}".repeat(11);
        assert_eq!(
            minify(&format!("{grown}<pre></pre>yyyyyyyyyyyyyyyyyyyy  >")),
            format!("{grown}<pre></pre>yyyyyyyyyyyyyyyyyyyy >")
        );
    }

    // From #322: where a block starts and ends, and what is text.

    #[test]
    fn minify_keeps_a_script_that_holds_other_tags_whole() {
        assert_eq!(
            minify("<script></pre><pre></script>"),
            "<script></pre><pre></script>"
        );
    }

    #[test]
    fn minify_matches_kept_tags_in_any_ascii_case() {
        assert_eq!(
            minify("<div>  <PRE>  a  </Pre>  </div>"),
            "<div> <PRE>  a  </Pre> </div>"
        );
    }

    #[test]
    fn minify_reads_an_open_tag_with_no_close_as_text() {
        assert_eq!(minify("<div>  <pre>  a  </div>"), "<div><pre> a </div>");
        assert_eq!(minify("<pre"), "<pre");
    }

    #[test]
    fn minify_removes_a_comment_that_holds_a_kept_tag() {
        assert_eq!(
            minify("<p>a</p><!-- <pre> --><p>b</p>  <pre> x </pre>"),
            "<p>a</p><p>b</p> <pre> x </pre>"
        );
    }

    #[test]
    fn minify_ends_a_block_at_an_end_tag_with_space_before_the_bracket() {
        let input = "<textarea>x</textarea ><script>const s = \"</textarea>  x\";</script>";
        assert_eq!(minify(input), input);
        assert_eq!(
            minify("<pre>  a  </PRE\n><i>  b  </i>"),
            "<pre>  a  </PRE\n><i> b </i>"
        );
        // `</pre x>` is no end tag.
        let input = "<pre>  a  </pre x>  b  </pre>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_keeps_a_textarea_whole() {
        assert_eq!(
            minify("<div>  <textarea>  a\n  b  </textarea>  </div>"),
            "<div> <textarea>  a\n  b  </textarea> </div>"
        );
    }

    #[test]
    fn minify_reads_title_content_as_text() {
        // A partial tag with an open quote does not hide the `<pre>` after it.
        let input = "<title>What does <a href=\" mean?</title><pre>first\nsecond</pre>";
        assert_eq!(minify(input), input);
        // A comment opener does not eat the title's end tag.
        let input = "<title><!--</title><script>const s = \"-->  x\";</script>";
        assert_eq!(minify(input), input);
        // A title that never closes is markup.
        assert_eq!(
            minify("<title>  a  <pre>  b  </pre>"),
            "<title> a <pre>  b  </pre>"
        );
    }

    #[test]
    fn minify_reads_a_quote_in_an_unquoted_value_as_a_character() {
        assert_eq!(
            minify("<p data-x=a=\">  hi  <pre>  x\n y  </pre>"),
            "<p data-x=a=\"> hi <pre>  x\n y  </pre>"
        );
        // A quoted value after `=` and spaces is still quoted.
        assert_eq!(
            minify("<p a= \"x>y\">  <pre>  x  </pre>"),
            "<p a= \"x>y\"> <pre>  x  </pre>"
        );
    }

    #[test]
    fn minify_reads_a_comment_opener_in_a_text_element_or_attribute_as_text() {
        let textarea = "<textarea><!--</textarea><script>const end = \"-->\";</script>";
        assert_eq!(minify(textarea), textarea);
        let attribute = "<a title=\"<!--\">x</a><script>var e = \"-->\";</script>";
        assert_eq!(minify(attribute), attribute);
        assert_eq!(
            minify("<a title='<!--'>x</a><b>  y </b><!-- c --><i>z</i>"),
            "<a title='<!--'>x</a><b> y </b><i>z</i>"
        );
    }

    #[test]
    fn minify_finishes_on_many_unclosed_tags_and_comment_openers() {
        let _ = minify(&"<pre ".repeat(20_000));
        let _ = minify(&"<pre>".repeat(20_000));
        let openers = "<!--".repeat(50_000);
        assert_eq!(minify(&openers), openers);
        assert!(minify(&format!("{openers}<pre>  a  </pre>")).ends_with("<pre>  a  </pre>"));
    }

    #[test]
    fn minify_never_traps_or_leaks_a_placeholder_on_tag_soup() {
        const PIECES: [&str; 14] = [
            "<pre>",
            "</pre>",
            "<script>",
            "</script>",
            "<style>",
            "</style>",
            "<code>",
            "</code>",
            "<!--",
            "-->",
            " ",
            "a",
            "\u{130}",
            "<",
        ];
        // Every sequence of up to 5 pieces.
        fn walk(stack: &mut Vec<usize>, seen: &mut usize) {
            let input: String = stack.iter().map(|&i| PIECES[i]).collect();
            let out = minify(&input);
            assert!(
                !out.contains('\0'),
                "leaked placeholder for {input:?}: {out:?}"
            );
            // Without comments in the input, no text is ever dropped.
            if !input.contains("<!--") {
                assert_eq!(
                    input.matches('a').count(),
                    out.matches('a').count(),
                    "lost text for {input:?}: {out:?}"
                );
            }
            *seen += 1;
            if stack.len() == 5 {
                return;
            }
            for i in 0..PIECES.len() {
                stack.push(i);
                walk(stack, seen);
                stack.pop();
            }
        }
        let mut seen = 0;
        walk(&mut Vec::new(), &mut seen);
        assert!(seen > 500_000);
    }
}
