//! What the two attribute passes write back around the attributes they keep,
//! drop or neuter: the text before and after a tag, the constructs that are
//! not tags, and the content of the text elements.

use crate::sanitize::attributes::{neuter_dangerous_uris, strip_event_handlers};

fn handlers(text: &str) -> String {
    strip_event_handlers(text)
}

fn uris(text: &str) -> String {
    neuter_dangerous_uris(text)
}

#[test]
fn text_around_a_tag_is_copied_as_it_is() {
    assert_eq!(handlers("a<b onclick=x>t"), "a<b >t");
    assert_eq!(handlers("abc"), "abc");
    assert_eq!(handlers(""), "");
    assert_eq!(handlers("a<b>c</b>d"), "a<b>c</b>d");
    assert_eq!(handlers("é<b onclick=x>ü日本"), "é<b >ü日本");
}

#[test]
fn a_dropped_attribute_takes_the_spaces_after_it() {
    assert_eq!(handlers("<b onclick=x   id=1 >"), "<b id=1 >");
    assert_eq!(
        handlers("<b id=1   onclick=x   class=c>"),
        "<b id=1   class=c>"
    );
    assert_eq!(handlers("<b\tonclick=x\tid=1>"), "<b\t\tid=1>");
    assert_eq!(handlers("<b onclick=x/>"), "<b >");
    assert_eq!(handlers("<b onclick='x'/>"), "<b />");
    assert_eq!(handlers("<b/onclick='x'/>"), "<b//>");
    assert_eq!(handlers("<b onclick=x\n>"), "<b \n>");
}

#[test]
fn the_name_and_whatever_follows_the_last_attribute_are_kept() {
    assert_eq!(handlers("<b  id=1  >"), "<b  id=1  >");
    assert_eq!(handlers("<b id=1/>"), "<b id=1/>");
    assert_eq!(handlers("<b id = 1 / >"), "<b id = 1 / >");
    assert_eq!(handlers("<B ID='1' onClick='2' Class>"), "<B ID='1' Class>");
    assert_eq!(handlers("</b onclick=x>"), "</b >");
    assert_eq!(handlers("<br/>x"), "<br/>x");
    assert_eq!(handlers("<a-b onx=1>"), "<a-b >");
}

#[test]
fn a_handler_is_on_and_a_letter() {
    for name in ["onclick", "ONCLICK", "onx", "onA", "on1x"] {
        let dropped = name != "on1x";
        let kept = format!("<b {name}=1>");
        let expected = if dropped {
            "<b >".to_string()
        } else {
            kept.clone()
        };
        assert_eq!(handlers(&kept), expected, "{name}");
    }
    for kept in [
        "<b on=1>",
        "<b o=1>",
        "<b xonclick=1>",
        "<b data-onclick=1>",
        "<b on-x=1>",
    ] {
        assert_eq!(handlers(kept), kept);
    }
}

#[test]
fn a_comment_is_copied_whole_or_dropped_when_it_never_ends() {
    assert_eq!(handlers("a<!-- c -->b"), "a<!-- c -->b");
    assert_eq!(handlers("a<!-->b"), "a<!-->b");
    assert_eq!(handlers("a<!--->b"), "a<!--->b");
    assert_eq!(handlers("a<!---->b"), "a<!---->b");
    assert_eq!(handlers("a<!-- c --!>b"), "a<!-- c --!>b");
    assert_eq!(
        handlers("a<!-- <b onclick=x> -->b"),
        "a<!-- <b onclick=x> -->b"
    );
    assert_eq!(handlers("a<!-- c"), "a");
    assert_eq!(handlers("a<!--"), "a");
    assert_eq!(handlers("a<!-"), "a");
    assert_eq!(handlers("a<!-- c --"), "a");
}

#[test]
fn the_other_constructs_are_deleted_up_to_their_first_bracket() {
    assert_eq!(handlers("a<!doctype html>b"), "ab");
    assert_eq!(handlers("a<?xml x?>b"), "ab");
    assert_eq!(handlers("a</ x>b"), "ab");
    assert_eq!(handlers("a<![CDATA[x]]>b"), "ab");
    assert_eq!(handlers("a<!x <b onclick=y>>z"), "a>z");
    assert_eq!(handlers("a<!x"), "a");
    assert_eq!(handlers("a<!"), "a");
    assert_eq!(handlers("a<?"), "a");
    assert_eq!(handlers("a</"), "a");
    assert_eq!(handlers("a</ "), "a");
}

#[test]
fn a_bracket_before_a_deleted_construct_becomes_text() {
    assert_eq!(handlers("a<<!x>b"), "a&lt;b");
    assert_eq!(handlers("a<<?x>b"), "a&lt;b");
    assert_eq!(handlers("a<</ x>b"), "a&lt;b");
    assert_eq!(handlers("a<<!x><<?y>b"), "a&lt;&lt;b");
    assert_eq!(handlers("a< <!x>b"), "a< b");
}

#[test]
fn a_bracket_that_starts_nothing_is_text() {
    assert_eq!(handlers("a< b"), "a< b");
    assert_eq!(handlers("a<"), "a<");
    assert_eq!(handlers("<"), "<");
    assert_eq!(handlers("<<"), "<<");
    assert_eq!(handlers("1<2>3"), "1<2>3");
    assert_eq!(handlers("a<=b"), "a<=b");
    assert_eq!(handlers("a<é>b"), "a<é>b");
}

#[test]
fn a_tag_that_never_closes_ends_the_text() {
    assert_eq!(handlers("x<b y"), "x");
    assert_eq!(handlers("x<b"), "x");
    assert_eq!(handlers("x<b id=\"1"), "x");
    assert_eq!(handlers("x<b id='1' onclick=\"2"), "x");
    assert_eq!(handlers("x<b>y<i"), "x<b>y");
}

#[test]
fn the_text_of_a_text_element_is_escaped_up_to_its_closer() {
    assert_eq!(
        handlers("<textarea>a<b</textarea>"),
        "<textarea>a&lt;b</textarea>"
    );
    assert_eq!(
        handlers("<title><i>x</title><i>"),
        "<title>&lt;i>x</title><i>"
    );
    assert_eq!(
        handlers("<TEXTAREA>x<y</TEXTAREA>"),
        "<TEXTAREA>x&lt;y</TEXTAREA>"
    );
    assert_eq!(handlers("<textarea>a<b"), "<textarea>a&lt;b");
    assert_eq!(
        handlers("<textarea></textarea><i>"),
        "<textarea></textarea><i>"
    );
    assert_eq!(
        handlers("<textarea onclick=x>a<b onclick=y></textarea>"),
        "<textarea >a&lt;b onclick=y></textarea>"
    );
    assert_eq!(
        handlers("<textarea>a<b</textareax>c</textarea>"),
        "<textarea>a&lt;b&lt;/textareax>c</textarea>"
    );
    assert_eq!(handlers("</textarea>a<b>"), "</textarea>a<b>");
    assert_eq!(handlers("<p>a<b>"), "<p>a<b>");
    assert_eq!(
        handlers("<textarea>é<ü</textarea>"),
        "<textarea>é&lt;ü</textarea>"
    );
}

#[test]
fn a_dangerous_value_is_replaced_and_its_quotes_and_name_are_kept() {
    assert_eq!(
        uris("<a href=\"javascript:x\">t</a>"),
        "<a href=\"#\">t</a>"
    );
    assert_eq!(uris("<a href='javascript:x'>"), "<a href='#'>");
    assert_eq!(uris("<a href=javascript:x>"), "<a href=#>");
    assert_eq!(uris("<a href = \"javascript:x\" >"), "<a href = \"#\" >");
    assert_eq!(
        uris("<a  HREF\t=\n'data:x'  id=1>"),
        "<a  HREF\t=\n'#'  id=1>"
    );
    assert_eq!(uris("<img src=vbscript:x alt=y>"), "<img src=# alt=y>");
    assert_eq!(
        uris("<use xlink:href='JAVASCRIPT:x'/>"),
        "<use xlink:href='#'/>"
    );
    assert_eq!(uris("<a href=\"&#106;avascript:x\">"), "<a href=\"#\">");
    assert_eq!(
        uris("a<a href=\"javascript:x\">b</a>c"),
        "a<a href=\"#\">b</a>c"
    );
}

#[test]
fn a_value_that_is_safe_or_not_a_link_is_kept() {
    for kept in [
        "<a href=\"https://a.test\">",
        "<a href>",
        "<a href=>",
        "<a href=\"\">",
        "<a data-src=\"data:x\">",
        "<a srcset=\"data:x\" nosrc=javascript:x>",
        "<a title=\"javascript:x\">",
        "<a HREFS=\"javascript:x\">",
        "<a href=\"x\" title=\"javascript:x\">",
    ] {
        assert_eq!(uris(kept), kept);
    }
}
