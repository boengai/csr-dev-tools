//! `html::minify`, compared on its whole output. The quirks pinned here are
//! what React shows today; a split keeps them.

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
    // Removing one comment can join the halves of another.
    assert_eq!(minify("<!<!--x-->-- y -->z"), "z");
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

// An opening tag is found by its first characters only.
#[test]
fn minify_starts_a_block_at_any_tag_that_begins_with_a_kept_name() {
    assert_eq!(
        minify("<preview>  a  </preview>  <pre>  b  </pre>"),
        "<preview>  a  </preview>  <pre>  b  </pre>"
    );
}

// The `pre` block is taken out first; `code` then takes its placeholder with
// it, and placeholders are put back oldest first.
#[test]
fn minify_loses_a_pre_block_that_sits_inside_a_code_block() {
    assert_eq!(
        minify("<code><pre> a </pre></code>"),
        "<code>\0PRESERVE_0\0</code>"
    );
    // The other way round nothing is lost.
    assert_eq!(
        minify("<pre> <code> a </code> </pre>"),
        "<pre> <code> a </code> </pre>"
    );
}

#[test]
fn minify_reads_a_placeholder_typed_into_the_input_as_one() {
    assert_eq!(
        minify("\0PRESERVE_0\0 <pre>x</pre>"),
        "<pre>x</pre> <pre>x</pre>"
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
        "\u{23a}</pre><PRE\n</pre>=",
    ] {
        assert_eq!(minify(input), input);
    }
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
