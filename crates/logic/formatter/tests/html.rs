//! `html::format`, compared on its whole output. The quirks pinned here are
//! what React shows today; a split keeps them.

use logic_formatter::html::format;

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
