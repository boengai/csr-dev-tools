//! The strippers by name, and the checks they make before they run.

use crate::sanitize::scan::{is_html_space, starts_with_ci};
use crate::sanitize::tags::{
    find_closing_tag, mentions_tag_ci, name_boundary_byte, name_end, strip_element_with_content,
    strip_self_closing_tag, strip_tag_any_form,
};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn html_space_is_five_chars() {
    for c in [' ', '\t', '\n', '\r', '\x0c'] {
        assert!(is_html_space(c), "{c:?}");
    }
    for c in ['a', '/', '>', '\u{a0}', '\x0b', '\0'] {
        assert!(!is_html_space(c), "{c:?}");
    }
}

#[test]
fn a_prefix_is_compared_without_regard_to_ascii_case() {
    let text = chars("xxScRiPt");
    assert!(starts_with_ci(&text, 2, "script"));
    assert!(starts_with_ci(&text, 0, "xx"));
    assert!(starts_with_ci(&text, 7, "t"));
    assert!(starts_with_ci(&text, 8, ""));
    assert!(!starts_with_ci(&text, 1, "script"));
    assert!(!starts_with_ci(&text, 2, "scripts"));
    assert!(!starts_with_ci(&text, 5, "pty"));
    assert!(!starts_with_ci(&text, 9, "a"));
    // `İ` is not an `i`, and `K` (Kelvin) is not a `k`: only ASCII folds.
    assert!(!starts_with_ci(&chars("\u{130}"), 0, "i"));
    assert!(!starts_with_ci(&chars("\u{212a}"), 0, "k"));
}

#[test]
fn a_name_ends_at_whitespace_a_slash_a_bracket_or_the_end() {
    for (at, ends) in [
        (1, true),
        (2, false),
        (3, true),
        (4, true),
        (5, true),
        (6, true),
    ] {
        assert_eq!(name_boundary_byte(b"a b\t/>", at), ends, "{at}");
    }
    assert!(name_boundary_byte(b"a\n", 1));
    assert!(name_boundary_byte(b"a\r", 1));
    assert!(name_boundary_byte(b"a\x0c", 1));
    assert!(name_boundary_byte(b"a", 1));
    assert!(name_boundary_byte(b"a", 7));
    for byte in [b'x', b'-', b'<', b'=', b'"', 0x0b, 0xa0] {
        assert!(!name_boundary_byte(&[b'a', byte], 1), "{byte}");
    }
}

#[test]
fn a_tag_is_mentioned_when_its_whole_name_follows_a_bracket() {
    for text in [
        "<script>",
        "<SCRIPT x>",
        "a<script",
        "<b><script/>",
        "<p><script\n",
        "<scripts><script>",
        "<a>x<Script\t>",
    ] {
        assert!(mentions_tag_ci(text, "script", false), "{text:?}");
    }
    for text in [
        "",
        "script",
        "<scripts>",
        "<scrip",
        "<script-x>",
        "</script>",
        "< script>",
        "<b><scr",
        "a<",
        "<",
        "<xscript>",
    ] {
        assert!(!mentions_tag_ci(text, "script", false), "{text:?}");
    }
}

#[test]
fn a_closing_tag_is_mentioned_when_its_whole_name_follows_a_bracket_and_a_slash() {
    for text in [
        "</script>",
        "a</SCRIPT >",
        "<b></script",
        "</scripts></script/>",
        "<</script",
    ] {
        assert!(mentions_tag_ci(text, "script", true), "{text:?}");
    }
    for text in [
        "<script>",
        "</scripts>",
        "</ script>",
        "<script></scrip>",
        "</",
        "<",
        "/script>",
        "script>",
    ] {
        assert!(!mentions_tag_ci(text, "script", true), "{text:?}");
    }
}

#[test]
fn a_name_ends_where_the_whole_name_ends() {
    let end = |text: &str, at: usize, name: &str| name_end(&chars(text), at, name);
    assert_eq!(end("<script>", 1, "script"), Some(7));
    assert_eq!(end("<SCRIPT x>", 1, "script"), Some(7));
    assert_eq!(end("<script", 1, "script"), Some(7));
    assert_eq!(end("x<script/>", 2, "script"), Some(8));
    assert_eq!(end("</script\n", 2, "script"), Some(8));
    assert_eq!(end("<script\t>", 1, "script"), Some(7));
    assert_eq!(end("<script\r>", 1, "script"), Some(7));
    assert_eq!(end("<script\x0c>", 1, "script"), Some(7));
    assert_eq!(end("<scripts>", 1, "script"), None);
    assert_eq!(end("<script-x>", 1, "script"), None);
    assert_eq!(end("<scrip", 1, "script"), None);
    assert_eq!(end("<script>", 2, "script"), None);
    assert_eq!(end("<b>", 1, "b"), Some(2));
}

#[test]
fn a_closing_tag_is_found_where_a_browser_reads_one() {
    let find = |text: &str, genuine: &[usize], from: usize| {
        let text = chars(text);
        let flags: Vec<bool> = (0..text.len()).map(|at| genuine.contains(&at)).collect();
        find_closing_tag(&text, &flags, from, "form")
    };
    assert_eq!(find("a</form>b", &[1], 0), Some(7));
    assert_eq!(find("a</form>b", &[1], 1), Some(7));
    assert_eq!(find("a</form>b", &[1], 2), None);
    assert_eq!(find("a</form>b", &[], 0), None);
    assert_eq!(find("<xform>", &[0], 0), None);
    assert_eq!(find("</forms></form >", &[0, 8], 0), Some(14));
    assert_eq!(find("</FORM", &[0], 0), Some(6));
    assert_eq!(find("<form></form>", &[0, 6], 1), Some(12));
}

#[test]
fn an_element_goes_with_its_content() {
    let strip = |text: &str, tag: &str| strip_element_with_content(text.to_string(), tag);
    assert_eq!(strip("a<script>x</script>b", "script"), "ab");
    assert_eq!(strip("<script>x</script>", "script"), "");
    assert_eq!(
        strip("a<SCRIPT q=\"</script>\">x</Script >b", "script"),
        "ab"
    );
    assert_eq!(strip("x<form>1</form>y<form>2</form>z", "form"), "xyz");
    assert_eq!(strip("a<script>x<script>y</script>b", "script"), "ab");
    assert_eq!(
        strip("a<scripts>x</scripts>b", "script"),
        "a<scripts>x</scripts>b"
    );
    assert_eq!(strip("no tag", "script"), "no tag");
}

#[test]
fn an_opener_with_no_closer_loses_only_its_tag() {
    let strip = |text: &str| strip_element_with_content(text.to_string(), "script");
    assert_eq!(strip("a<script>x"), "ax");
    assert_eq!(strip("a<script q='>'>x"), "ax");
    assert_eq!(strip("a<script>x<script>y"), "axy");
    assert_eq!(strip("a<script>x</script>b<script>y"), "aby");
    assert_eq!(strip("<script"), "");
}

#[test]
fn a_closer_in_an_attribute_or_a_comment_does_not_end_the_element() {
    let strip = |text: &str| strip_element_with_content(text.to_string(), "form");
    assert_eq!(strip("a<form x=</form>>q</form>b"), "ab");
    assert_eq!(strip("a<form><!-- </form> -->q</form>b"), "ab");
    assert_eq!(strip("a<form>q<xform>r</form>b"), "ab");
    assert_eq!(
        strip("a<p title=\"<form>\">q</p>"),
        "a<p title=\"<form>\">q</p>"
    );
}

#[test]
fn a_self_closing_variant_goes_whole() {
    let strip = |text: &str| strip_self_closing_tag(text.to_string(), "svg");
    assert_eq!(strip("a<svg/onload=x>b"), "ab");
    assert_eq!(strip("a<svg onload='>'>b"), "ab");
    assert_eq!(strip("a<SVG\n>b<svg x>c"), "abc");
    assert_eq!(strip("a<svgs>b"), "a<svgs>b");
    assert_eq!(strip("a<svg"), "a<svg");
    assert_eq!(strip("a<svg>"), "a");
    assert_eq!(strip("a<svg/>"), "a");
    assert_eq!(strip("a<svg x"), "a");
    assert_eq!(strip("none"), "none");
}

#[test]
fn a_tag_goes_in_any_form() {
    let strip = |text: &str| strip_tag_any_form(text.to_string(), "base");
    assert_eq!(strip("a<base href=x>b"), "ab");
    assert_eq!(strip("a</base>b"), "ab");
    assert_eq!(strip("a</BASE >b</base\n>c"), "abc");
    assert_eq!(strip("a<base/>b</base>c<base>d"), "abcd");
    assert_eq!(strip("a</bases>b"), "a</bases>b");
    assert_eq!(strip("a</base x='>'>b"), "ab");
    assert_eq!(strip("a<p title=\"</base>\">b"), "a<p title=\"</base>\">b");
    assert_eq!(strip("a</base"), "a");
    assert_eq!(strip("none"), "none");
}
