//! `html::format` and `html::minify`, compared on their whole output. The
//! quirks pinned here are what React shows today; a split keeps them.

use logic_formatter::html::{format, minify};

fn beautify(input: &str) -> String {
    format(input, 2, false)
}

#[test]
fn format_nests_each_tag_and_text_on_its_own_line() {
    assert_eq!(
        beautify("<div><p>hello</p></div>"),
        "<div>\n  <p>\n    hello\n  </p>\n</div>"
    );
    assert_eq!(
        beautify("  <ul>\n\n  <li>  a b \u{a0}</li><li></li>\t</ul>  "),
        "<ul>\n  <li>\n    a b\n  </li>\n  <li>\n  </li>\n</ul>"
    );
}

#[test]
fn format_indents_with_the_width_it_is_given_or_one_tab() {
    assert_eq!(
        format("<a><b>x</b></a>", 4, false),
        "<a>\n    <b>\n        x\n    </b>\n</a>"
    );
    assert_eq!(
        format("<a><b>x</b></a>", 4, true),
        "<a>\n\t<b>\n\t\tx\n\t</b>\n</a>"
    );
    assert_eq!(format("<a><b></b></a>", 0, false), "<a>\n<b>\n</b>\n</a>");
}

#[test]
fn format_indents_a_paragraph_in_a_div() {
    assert_eq!(
        format("<div><p>hello</p></div>", 4, false),
        "<div>\n    <p>\n        hello\n    </p>\n</div>"
    );
    assert_eq!(
        format("<div><p>hello</p></div>", 1, true),
        "<div>\n\t<p>\n\t\thello\n\t</p>\n</div>"
    );
}

#[test]
fn format_does_not_indent_after_a_void_element() {
    for tag in [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
        "source", "track", "wbr",
    ] {
        let input = format!("<p><{tag}><{} a=1>x", tag.to_uppercase());
        let expected = format!("<p>\n  <{tag}>\n  <{} a=1>\n  x", tag.to_uppercase());
        assert_eq!(beautify(&input), expected);
    }
    assert_eq!(beautify("<p>< br >x"), "<p>\n  < br >\n  x");
    // The name also ends at a slash that does not close the tag.
    assert_eq!(beautify("<br/x>y"), "<br/x>\ny");
    assert_eq!(beautify("<brx>y"), "<brx>\n  y");
}

#[test]
fn format_does_not_indent_after_a_self_closing_tag() {
    assert_eq!(beautify("<a><x /><y/ >z"), "<a>\n  <x />\n  <y/ >\n  z");
}

#[test]
fn format_never_goes_left_of_the_margin() {
    assert_eq!(
        beautify("</a></b><c>x< /c>y"),
        "</a>\n</b>\n<c>\n  x\n< /c>\ny"
    );
}

#[test]
fn format_keeps_a_comment_whole() {
    assert_eq!(beautify("<a><!-- <b> --></a>"), "<a>\n  <!-- <b> -->\n</a>");
    assert_eq!(beautify("<!----><!--->--><x>"), "<!---->\n<!--->-->\n<x>");
    // The closing mark is looked for after the whole opening one.
    assert_eq!(beautify("<!-->x-->"), "<!-->x-->");
    assert_eq!(beautify("<!-->"), "<!-->");
}

#[test]
fn format_reads_a_comment_that_never_closes_as_a_tag() {
    assert_eq!(beautify("<!-- a > b"), "<!-- a >\n  b");
    assert_eq!(beautify("<!--"), "<\n!--");
    assert_eq!(beautify("<!- x -->y"), "<!- x -->\n  y");
}

#[test]
fn format_indents_after_a_doctype() {
    assert_eq!(
        beautify("<!DOCTYPE html><html></html>"),
        "<!DOCTYPE html>\n  <html>\n  </html>"
    );
}

#[test]
fn format_skips_a_greater_than_inside_quotes() {
    assert_eq!(
        beautify("<a t=\">'\" u='>\"'>x</a>"),
        "<a t=\">'\" u='>\"'>\n  x\n</a>"
    );
}

#[test]
fn format_puts_a_lone_less_than_on_its_own_line() {
    assert_eq!(beautify("a < b"), "a\n<\nb");
    assert_eq!(beautify("<a \"x>"), "<\na \"x>");
    assert_eq!(beautify("<<>"), "<<>");
}

#[test]
fn format_returns_nothing_for_blank_input() {
    assert_eq!(beautify(""), "");
    assert_eq!(beautify("   "), "");
}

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
