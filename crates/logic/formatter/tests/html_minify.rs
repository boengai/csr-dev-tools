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
    // No `>` at or after the opening tag.
    assert_eq!(minify("</pre>  <pre a  b"), "</pre><pre a b");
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

// The tags are found in a lowercased copy, and its offsets are used on the
// original. `İ` grows by a byte when lowercased and the Kelvin sign shrinks by
// two, so the block taken out is shifted.
#[test]
fn minify_shifts_a_block_after_a_character_that_changes_length_in_lowercase() {
    assert_eq!(
        minify("\u{130}<pre>  a  </pre>  z  "),
        "\u{130}<pre>  a  </pre>  z"
    );
    assert_eq!(
        minify("\u{130}<pre>  a  </pre>  z   !"),
        "\u{130}<pre>  a  </pre>  z !"
    );
    assert_eq!(
        minify("\u{212a}\u{212a}\u{212a}\u{212a}abcdefgh<pre>xxxx  </pre>"),
        "\u{212a}\u{212a}\u{212a}\u{212a}abcdefgh<pre>xxxx </pre>"
    );
}

#[test]
fn minify_returns_nothing_for_blank_input() {
    assert_eq!(minify(""), "");
    assert_eq!(minify("  \n "), "");
}

// A closing tag that ends right where the opening one starts takes out an empty
// block. After a shifted offset that splits the opening tag, and nothing is kept.
#[test]
fn minify_takes_out_an_empty_block_between_adjacent_tags() {
    assert_eq!(
        minify("\u{23a}</pre><PRE\n</pre>="),
        "\u{23a}</pre><PRE </pre>="
    );
}

// From here on, the minifier trapped or never returned while its logic was in
// the wasm crate.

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

// A stray `</pre>` that ends where `<pre>` starts leaves an empty block's
// placeholder between them. A later `script` block swallows it, and
// placeholders are put back oldest first, so it stays in the output.
#[test]
fn minify_leaves_a_placeholder_when_a_block_swallows_an_empty_one() {
    assert_eq!(
        minify("<script></pre><pre></script>"),
        "<script></pre>\0PRESERVE_0\0<pre></script>"
    );
}

#[test]
fn minify_leaves_a_block_unkept_when_its_shifted_offsets_miss_the_text() {
    // Past the end.
    assert_eq!(minify("\u{130}<pre>  a  </pre>"), "\u{130}<pre> a </pre>");
    // Inside the Kelvin sign.
    assert_eq!(minify("\u{212a}<pre>  </pre>"), "\u{212a}<pre></pre>");
}

// Shifted far enough, the block taken out holds neither tag, so the same tags
// are found again each time.
#[test]
fn minify_returns_when_a_shifted_block_never_takes_its_tags_out() {
    let grown = "\u{130}".repeat(11);
    let input = format!("{grown}<pre></pre>yyyyyyyyyyyyyyyyyyyy  >");
    assert_eq!(
        minify(&input),
        format!("{grown}<pre></pre>yyyyyyyyyyyyyyyyyyyy >")
    );
}
