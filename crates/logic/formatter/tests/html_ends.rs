//! Where a tag or a comment ends in `html::format`: the first `>` outside
//! quotes, and the first `-->`. A `<` that nothing closes is text. The
//! pairs differ by where a quote opens or closes, and by what is left open.

use logic_formatter::html::format;

#[test]
fn a_tag_ends_at_the_first_bracket_outside_quotes_and_a_comment_at_its_dashes() {
    for (input, expected) in [
        ("<a title=\">\">x</a>", "<a title=\">\">\n  x\n</a>"),
        ("<a title='>'>x</a>", "<a title='>'>\n  x\n</a>"),
        ("<a title=\"'>\">x</a>", "<a title=\"'>\">\n  x\n</a>"),
        ("<a title='\">'>x</a>", "<a title='\">'>\n  x\n</a>"),
        ("<a \"x>y", "<\na \"x>y"),
        ("<a 'x>y", "<\na 'x>y"),
        ("<a '<b>", "<\na '\n<b>"),
        ("<a \"<b>", "<\na \"\n<b>"),
        ("<a \"<b>' >c", "<\na \"\n<b>\n  ' >c"),
        ("<a '<b>\" >c", "<\na '\n<b>\n  \" >c"),
        ("<a '\"<b>c", "<\na '\"\n<b>\n  c"),
        ("<a \"'<b>c", "<\na \"'\n<b>\n  c"),
        ("<a '' \"\" ><b>", "<a '' \"\" >\n  <b>"),
        ("<a '\"' ><b>", "<a '\"' >\n  <b>"),
        ("<a \"'\" ><b>", "<a \"'\" >\n  <b>"),
        ("<!---->", "<!---->"),
        ("<!-- x -->", "<!-- x -->"),
        ("<!-->", "<!-->"),
        ("<!--->", "<!--->"),
        ("<!-- a --> <!-- b -->", "<!-- a -->\n<!-- b -->"),
        ("<!-- never", "<\n!-- never"),
        ("<!-- a --><!-- never", "<!-- a -->\n<\n!-- never"),
        ("<!--x-->y-->", "<!--x-->\ny-->"),
        (
            "<!-- a --><!-- b --><p>x</p>",
            "<!-- a -->\n<!-- b -->\n<p>\n  x\n</p>",
        ),
        ("<!--", "<\n!--"),
        ("<!-", "<\n!-"),
        ("<!", "<\n!"),
        ("<", "<"),
        ("a < b", "a\n<\nb"),
        ("<>", "<>"),
        ("< >", "< >"),
        ("<<a>", "<<a>"),
        ("<a><!--x--></a>", "<a>\n  <!--x-->\n</a>"),
        ("<a>\n<!--\n-->\n</a>", "<a>\n  <!--\n-->\n</a>"),
        ("<!-- x -- >", "<!-- x -- >"),
        ("<!-- x --\n>", "<!-- x --\n>"),
        ("<a<!-- c -->", "<a<!-- c -->"),
        ("<!-- <a> -->", "<!-- <a> -->"),
        ("<!-- '\" -->x<a>", "<!-- '\" -->\nx\n<a>"),
        ("x<!--", "x\n<\n!--"),
        ("<!--x--", "<\n!--x--"),
        ("<!--x-->", "<!--x-->"),
    ] {
        assert_eq!(format(input, 2, false), expected, "{input:?}");
    }
}
