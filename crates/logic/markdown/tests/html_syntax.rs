//! How the HTML itself is read, as whole Markdown outputs.
//!
//! Every expected value is the output of the crate as it was before the split.

use logic_markdown::html_to_markdown;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(html_to_markdown(input), *expected, "input: {input:?}");
    }
}

#[test]
fn entities() {
    check(ENTITIES);
}

const ENTITIES: &[(&str, &str)] = &[
    ("&amp;&lt;&gt;&quot;&apos;&nbsp;|", "&<>\"'\u{a0}|\n"),
    (
        "&bogus; &#39; &; & &amp &ampx; &lt&gt",
        "&bogus &#39 & & & &ampx <>\n",
    ),
    (
        "&abcdefghijk; &abcdefghijkl; &abcdefghijklmnop;",
        "&abcdefghijk &abcdefghijkl; &abcdefghijklmnop;\n",
    ),
    ("&a<b>x</b>", "&a**x**\n"),
    ("&x y;", "&x y;\n"),
    ("&", "&\n"),
    ("a&", "a&\n"),
    ("&é🎉é🎉é🎉é🎉;", "&é🎉é🎉é🎉é🎉;\n"),
    ("<a href=\"&quot;&bogus;\">t</a>", "[t](\"&bogus)\n"),
    ("&AMP;", "&AMP\n"),
];

#[test]
fn comments_and_stray_tags() {
    check(COMMENTS_AND_STRAY_TAGS);
}

const COMMENTS_AND_STRAY_TAGS: &[(&str, &str)] = &[
    ("a<!-- c -->b", "ab\n"),
    ("a<!-- <p>x</p> -->b", "ab\n"),
    ("a<!-- open", "a\n"),
    ("a<!-->b-->c", "ac\n"),
    ("a<!--->b", "a\n"),
    ("</p>a</div>b", "ab\n"),
    ("</p", ""),
    ("a</", "a\n"),
    ("<b>a</i>c", "**a**c\n"),
    ("<b><i>a</b>c</i>d", "**_a_**cd\n"),
    ("<p>a</p >b", "a\n\nb\n"),
    ("<p>a</P>b", "a\n\nb\n"),
    ("<p>a</p x=\"1\">b", "a\n\nb\n"),
    ("<p>a</p", "a\n"),
    ("<p>a</px>b</p>", "a\n\nb\n"),
    ("<!DOCTYPE html><p>a</p>", "a\n"),
    ("<div><!-- </div> -->a</div>b", "ab\n"),
];

#[test]
fn attributes() {
    check(ATTRIBUTES);
}

const ATTRIBUTES: &[(&str, &str)] = &[
    ("<a HREF=\"U\">t</a>", "[t](U)\n"),
    ("<a href='a\"b'>t</a>", "[t](a\"b)\n"),
    ("<a href=u>t</a>", "[t](u)\n"),
    ("<a href = \"u\" >t</a>", "[t](u)\n"),
    ("<a\nhref\n=\n\"u\"\r>t</a>", "[t](u)\n"),
    ("<a href=\"unterminated>t</a>", "[](unterminated>t</a>)\n"),
    ("<a href=>t</a>", "[t]()\n"),
    ("<a =\"x\" href=\"u\">t</a>", "[t](u)\n"),
    ("<a == =href=\"u\">t</a>", "[t](u)\n"),
    ("<a href>t</a>", "[t]()\n"),
    ("<a x href=\"u\">t</a>", "[t](u)\n"),
    ("<a href=u/v>t</a>", "[](u)v>t\n"),
    ("<a href=u\tx>t</a>", "[t](u)\n"),
    ("<a href=u\nx>t</a>", "[t](u)\n"),
    ("<a href=u\rx>t</a>", "[t](u\rx)\n"),
    ("<img alt=a b src=s>", "![a](s)\n"),
    ("<img\ralt=\"a\"\rsrc=\"s\">", "![a](s)\n"),
    ("<img alt=\"a\"src=\"s\">", "![a](s)\n"),
    ("<img alt=\"é🎉\" src=\"é\">", "![é🎉](é)\n"),
    ("<a href=\"u\"", "[](u)\n"),
    ("<a href=", "[]()\n"),
    ("<a href", "[]()\n"),
    ("<a ", "[]()\n"),
    ("<a", "[]()\n"),
    ("<img src=\"s\" /", "![](s)\n"),
    ("<a / href=\"u\">t</a>", "[]() href=\"u\">t\n"),
    ("<a b\r=\"1\" href=\"u\">t</a>", "[t](u)\n"),
];

#[test]
fn tag_syntax() {
    check(TAG_SYNTAX);
}

const TAG_SYNTAX: &[(&str, &str)] = &[
    ("<br/>a<br />b", "a\nb\n"),
    ("<b/>a", "****a\n"),
    ("<b />a", "****a\n"),
    ("<b/ x>a", "**** x>a\n"),
    ("< b>a</b>", "**a**\n"),
    ("a < b", "a ****\n"),
    ("<\n\t\r b >x</b>", "**x**\n"),
    ("<P>a</P>", "a\n"),
    ("<>x<b>y</b>", "<x**y**\n"),
    ("<>", "<\n"),
    ("<", "<\n"),
    ("a<", "a<\n"),
    ("< ", "<\n"),
    ("<  >z", "<z\n"),
    ("<//>z", "z\n"),
    ("< /p>z", "<p>z\n"),
    ("<>é🎉<i>y</i>", "<é🎉_y_\n"),
    ("<<b>a</b>", "a\n"),
    ("<b<i>a", "a\n"),
    ("<é>a</é>", "a\n"),
    ("<a\u{c}b>c", "c\n"),
    ("<b>a<>b</b>c", "**a<b**c\n"),
    ("<i><", "_<_\n"),
    ("<i>< >", "_<_\n"),
    ("x<img>y<input>z", "x![]()yz\n"),
];
