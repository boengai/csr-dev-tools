//! Where a start tag ends in `html::minify`, and what that hides. An attribute
//! value can hold a `>` or a `<!--`, so a comment opener inside a start tag is
//! text and one after it is a comment; the pairs below differ by where the tag
//! ends. `<title>` holds text only.

use logic_formatter::html::minify;

#[test]
fn a_quoted_value_hides_a_closing_bracket_and_a_comment_opener() {
    for input in [
        r#"<a title="><!-- c -->">x</a>"#,
        "<a title='><!-- c -->'>x</a>",
        // Whitespace between the `=` and the quote.
        r#"<a title = "><!-- c -->">x</a>"#,
        // A quote straight after another value.
        r#"<a t='x'u="><!-- c -->">y</a>"#,
        r#"<a t="x"u="><!-- c -->">y</a>"#,
        // An unquoted value, and then one that is quoted.
        r#"<a t=x u="><!-- c -->">y</a>"#,
        r#"<a t= x u="><!-- c -->">y</a>"#,
    ] {
        assert_eq!(minify(input), input);
    }
    assert_eq!(
        minify(r#"<a t=">"u=">"><!-- c --></a>"#),
        r#"<a t=">"u=">"></a>"#
    );
}

#[test]
fn a_quote_ends_at_the_same_quote() {
    assert_eq!(minify(r#"<a t="x"><!-- c --></a>"#), r#"<a t="x"></a>"#);
    assert_eq!(
        minify(r#"<a t="x" u=y><!-- c --></a>"#),
        r#"<a t="x" u=y></a>"#
    );
    // The other quote is a character in it.
    assert_eq!(
        minify(r#"<a t="'><!-- c -->">x</a>"#),
        r#"<a t="'><!-- c -->">x</a>"#
    );
    assert_eq!(
        minify(r#"<a t='"><!-- c -->'>x</a>"#),
        r#"<a t='"><!-- c -->'>x</a>"#
    );
}

#[test]
fn an_unquoted_value_ends_at_whitespace_or_the_bracket() {
    assert_eq!(minify("<a t=x><!-- c --></a>"), "<a t=x></a>");
    assert_eq!(minify("<a t= x><!-- c --></a>"), "<a t= x></a>");
    assert_eq!(minify("<a href=x><!-- c --></a>"), "<a href=x></a>");
    // A quote and an `=` in it are characters.
    assert_eq!(
        minify(r#"<a t=x="><!-- c -->">y</a>"#),
        r#"<a t=x=">">y</a>"#
    );
    assert_eq!(
        minify(r#"<a t=xy="><!-- c -->">z</a>"#),
        r#"<a t=xy=">">z</a>"#
    );
}

#[test]
fn a_start_tag_that_never_closes_takes_the_rest() {
    assert_eq!(minify(r#"<a t="x"#), r#"<a t="x"#);
    assert_eq!(minify("<a <!-- c -->  x"), "<a <!-- c --> x");
}

#[test]
fn a_comment_right_after_a_tag_or_a_block_or_a_comment_is_dropped() {
    assert_eq!(minify("<a><!-- c --><pre> x </pre>"), "<a><pre> x </pre>");
    assert_eq!(minify("<!-- a --><!-- b -->  c"), "c");
    assert_eq!(minify("<!-- a --><pre> x </pre>"), "<pre> x </pre>");
    assert_eq!(
        minify("<pre> a </pre><pre> b </pre>"),
        "<pre> a </pre><pre> b </pre>"
    );
    assert_eq!(minify("<title></title><!-- c -->"), "<title></title>");
    assert_eq!(minify("<br><pre> x </pre>"), "<br><pre> x </pre>");
    // `<!-->` closes itself.
    assert_eq!(minify("<!-->  x <!-- c -->  y"), "x y");
}

#[test]
fn a_title_holds_text_only() {
    for input in [
        "<title><!-- c --></title>",
        "<title><!-- c --></TITLE>",
        "<title/><!-- c --></title>",
        "<title\t><!-- c --></title>",
        r#"x <title a=">"><!-- c --></title>"#,
        r#"<p></p><title a=">"><!-- c --></title>"#,
    ] {
        let expected = input.replace('\t', " ");
        assert_eq!(minify(input), expected);
    }
    assert_eq!(
        minify("<title><!-- c --></title ><!-- d -->"),
        "<title><!-- c --></title >"
    );
}

#[test]
fn only_a_title_tag_starts_a_title() {
    // Names that are not `title`, whatever follows the sixth character.
    assert_eq!(
        minify("<small></small><title><!-- c --></title>"),
        "<small></small><title><!-- c --></title>"
    );
    assert_eq!(minify("<p><!-- c --></title>"), "<p></title>");
    assert_eq!(
        minify("<titlex><!-- c --></titlex><!-- d -->"),
        "<titlex></titlex>"
    );
    assert_eq!(minify("<abcdef><!-- c --></title>"), "<abcdef></title>");
    assert_eq!(minify("<abcde><!-- c --></title>"), "<abcde></title>");
}

#[test]
fn a_title_that_never_closes_is_a_tag() {
    assert_eq!(
        minify("<title><!-- c --><title><!-- d -->"),
        "<title><title>"
    );
}

#[test]
fn a_placeholder_typed_into_the_input_is_text() {
    for input in [
        "\0\u{30}\0<pre> x </pre>",
        "\u{1}0\u{1}<pre> x </pre>",
        "\u{1}0\u{1} \0\u{30}\0 <pre> x </pre>",
    ] {
        assert_eq!(minify(input), input);
    }
    assert_eq!(
        minify("\0\u{30}\0 <pre> x </pre> a  b"),
        "\0\u{30}\0 <pre> x </pre> a b"
    );
}

#[test]
fn a_block_ends_at_the_end_tag_with_whitespace_before_its_bracket() {
    assert_eq!(minify("<pre>x</pre   >  y"), "<pre>x</pre   > y");
    assert_eq!(minify("<pre>x</pre\n>  y"), "<pre>x</pre\n> y");
    assert_eq!(
        minify("<pre> x </pre ><pre> y </pre>"),
        "<pre> x </pre ><pre> y </pre>"
    );
    assert_eq!(minify("<pre></pre>"), "<pre></pre>");
    assert_eq!(minify("<pre ></pre>  a"), "<pre ></pre> a");
    assert_eq!(minify("<pre\n>  a  </PRE>  b"), "<pre\n>  a  </PRE> b");
    // The first `>` is the one that ends the opening tag, even in a quote.
    assert_eq!(
        minify("<pre x=\"</pre>\">  y </pre>  z"),
        "<pre x=\"</pre>\">  y </pre> z"
    );
}

#[test]
fn a_block_needs_the_whole_tag_name_and_an_end_tag() {
    assert_eq!(minify("<pre/>  </pre>"), "<pre/>  </pre>");
    assert_eq!(
        minify("<preX> a </preX> <pre> b </pre>"),
        "<preX> a </preX> <pre> b </pre>"
    );
}
