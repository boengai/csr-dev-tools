//! The tokenizer's scans, read for their exact positions: where a tag, a
//! comment or a closer ends is what the strippers cut at.

use crate::sanitize::scan::{
    bogus_end, comment_end, find_closer, real_tag_starts, scan_tag, skip_while, tag_end,
};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// The attributes of the tag whose name ends at `from`: name, value, and where
/// the attribute ends; then where the tag ends and whether it closed.
type Scanned = (Vec<(String, Option<String>, usize)>, usize, bool);

fn scan(text: &str, from: usize) -> Scanned {
    let chars = chars(text);
    let (attrs, end, closed) = scan_tag(&chars, from);
    let attrs = attrs
        .iter()
        .map(|attr| {
            let name = chars[attr.start..attr.name_end].iter().collect();
            let value = attr
                .value
                .as_ref()
                .map(|value| chars[value.start..value.end].iter().collect());
            (name, value, attr.end)
        })
        .collect();
    (attrs, end, closed)
}

fn attr(name: &str, value: Option<&str>, end: usize) -> (String, Option<String>, usize) {
    (name.into(), value.map(String::from), end)
}

#[test]
fn skip_while_stops_at_the_first_char_that_fails() {
    let aab = chars("aab");
    let is_a = |c| c == 'a';
    assert_eq!(skip_while(&aab, 0, is_a), 2);
    assert_eq!(skip_while(&aab, 1, is_a), 2);
    assert_eq!(skip_while(&aab, 2, is_a), 2);
    assert_eq!(skip_while(&aab, 3, is_a), 3);
    assert_eq!(skip_while(&aab, 9, is_a), 9);
    assert_eq!(skip_while(&chars("aaa"), 0, is_a), 3);
    assert_eq!(skip_while(&[], 0, is_a), 0);
}

#[test]
fn a_tag_without_attributes_ends_at_its_bracket() {
    assert_eq!(scan(">x", 0), (vec![], 1, true));
    assert_eq!(scan("a>x", 1), (vec![], 2, true));
    assert_eq!(scan("a / >x", 1), (vec![], 5, true));
}

#[test]
fn attributes_have_unquoted_and_quoted_values() {
    let (attrs, end, closed) = scan("a x=1 y=\"2\" z='3' w>", 1);
    assert_eq!(
        attrs,
        [
            attr("x", Some("1"), 5),
            attr("y", Some("2"), 11),
            attr("z", Some("3"), 17),
            attr("w", None, 19),
        ]
    );
    assert_eq!((end, closed), (20, true));
}

#[test]
fn an_attribute_records_where_its_value_and_quote_are() {
    let chars = chars("a x = 'v w' >");
    let (attrs, end, closed) = scan_tag(&chars, 1);
    let [one] = &attrs[..] else {
        panic!("one attribute")
    };
    assert_eq!((one.start, one.name_end, one.end), (2, 3, 11));
    let value = one.value.as_ref().expect("a value");
    assert_eq!((value.start, value.end, value.quote), (7, 10, Some('\'')));
    assert_eq!((end, closed), (13, true));
    let (attrs, _, _) = scan_tag(&self::chars("a x= v>"), 1);
    let value = attrs[0].value.as_ref().expect("a value");
    assert_eq!((value.start, value.end, value.quote), (5, 6, None));
}

#[test]
fn spaces_may_surround_the_equals_sign() {
    for text in ["a x=v>", "a x =v>", "a x= v>", "a x = v>", "a x\t=\nv >"] {
        let (attrs, _, closed) = scan(text, 1);
        assert_eq!(attrs.len(), 1, "{text:?}");
        assert_eq!(attrs[0].1.as_deref(), Some("v"), "{text:?}");
        assert!(closed, "{text:?}");
    }
}

#[test]
fn a_bracket_inside_a_quoted_value_does_not_end_the_tag() {
    assert_eq!(
        scan("a x='>' y>z", 1),
        (vec![attr("x", Some(">"), 7), attr("y", None, 9)], 10, true)
    );
    assert_eq!(tag_end(&chars("a x='>' y>z"), 1), 10);
}

#[test]
fn the_first_char_of_a_name_is_part_of_it_even_when_it_is_an_equals_sign() {
    assert_eq!(scan("a =x>", 1), (vec![attr("=x", None, 4)], 5, true));
    assert_eq!(
        scan("a =\"x onclick=y>", 1),
        (
            vec![attr("=\"x", None, 5), attr("onclick", Some("y"), 15)],
            16,
            true
        )
    );
}

#[test]
fn a_slash_separates_names_and_does_not_end_an_unquoted_value() {
    assert_eq!(
        scan("a/b/c x=a/b>", 1),
        (
            vec![
                attr("b", None, 3),
                attr("c", None, 5),
                attr("x", Some("a/b"), 11)
            ],
            12,
            true
        )
    );
}

#[test]
fn a_tag_that_never_closes_ends_with_the_text() {
    assert_eq!(
        scan("a x=\"abc", 1),
        (vec![attr("x", Some("abc"), 8)], 8, false)
    );
    assert_eq!(scan("a x=", 1), (vec![attr("x", Some(""), 4)], 4, false));
    assert_eq!(
        scan("a x y", 1),
        (vec![attr("x", None, 3), attr("y", None, 5)], 5, false)
    );
    assert_eq!(scan("a", 1), (vec![], 1, false));
    assert_eq!(scan("ab", 5), (vec![], 2, false));
    assert_eq!(scan("a x=>", 1), (vec![attr("x", Some(""), 4)], 5, true));
}

#[test]
fn a_comment_ends_at_its_first_closer() {
    let end = |text: &str, at: usize| comment_end(&chars(text), at);
    assert_eq!(end("<!-->x", 0), Some(5));
    assert_eq!(end("<!--->x", 0), Some(6));
    assert_eq!(end("<!---->", 0), Some(7));
    assert_eq!(end("<!-- a -->b", 0), Some(10));
    assert_eq!(end("<!-- a --!>b", 0), Some(11));
    assert_eq!(end("<!--a--->", 0), Some(9));
    assert_eq!(end("<!--a--!>", 0), Some(9));
    assert_eq!(end("<!-- a --> --!> -->", 0), Some(10));
    assert_eq!(end("<!-- a --!> -->", 0), Some(11));
    assert_eq!(end("xx<!-- a -->", 2), Some(12));
    assert_eq!(end("xx<!-->", 2), Some(7));
    assert_eq!(end("xx<!--->", 2), Some(8));
}

#[test]
fn a_comment_that_does_not_close_has_no_end() {
    let end = |text: &str| comment_end(&chars(text), 0);
    for text in [
        "<!--",
        "<!-- a",
        "<!-- a --",
        "<!-- a --!",
        "<!-- a --! >",
        "<!-- a -- >",
        "<!-- a ->",
        "<!--a-",
        "<!--a-- ",
    ] {
        assert_eq!(end(text), None, "{text:?}");
    }
}

#[test]
fn a_closer_is_the_close_tag_of_that_name_and_nothing_longer() {
    let find = |text: &str, from: usize| find_closer(&chars(text), from, "script");
    assert_eq!(find("a</script>b", 0), 1);
    assert_eq!(find("a</script>b", 1), 1);
    assert_eq!(find("a</script>b", 2), 11);
    assert_eq!(find("</SCRIPT >", 0), 0);
    assert_eq!(find("</script/>", 0), 0);
    assert_eq!(find("x</Script\t>", 0), 1);
    assert_eq!(find("</scriptx></script>", 0), 10);
    assert_eq!(find("</script", 0), 8);
    assert_eq!(find("<script></scrip>", 0), 16);
    assert_eq!(find("a<b></script", 0), 12);
    assert_eq!(find("", 0), 0);
    assert_eq!(find("abc", 7), 3);
}

#[test]
fn a_bogus_construct_ends_after_its_first_bracket() {
    let end = |text: &str, at: usize| bogus_end(&chars(text), at);
    assert_eq!(end("<!x>y", 0), 4);
    assert_eq!(end("<?a>", 0), 4);
    assert_eq!(end("<!>", 0), 3);
    assert_eq!(end("ab<!>", 2), 5);
    assert_eq!(end("ab<!x>y>", 2), 6);
    assert_eq!(end("<!x", 0), 3);
    assert_eq!(end("<!", 0), 2);
    assert_eq!(end("<!x y>>", 0), 6);
}

/// The indices of the `true` marks, for the `visible` and `genuine` arrays.
fn marks(text: &str) -> (Vec<usize>, Vec<usize>) {
    let starts = real_tag_starts(&chars(text));
    let at = |flags: &[bool]| {
        flags
            .iter()
            .enumerate()
            .filter_map(|(index, &on)| on.then_some(index))
            .collect()
    };
    (at(&starts.visible), at(&starts.genuine))
}

fn same(at: &[usize]) -> (Vec<usize>, Vec<usize>) {
    (at.to_vec(), at.to_vec())
}

#[test]
fn a_tag_start_is_a_bracket_and_a_letter_or_a_slash_and_a_letter() {
    assert_eq!(marks("<a>b"), same(&[0]));
    assert_eq!(marks("</a>"), same(&[0]));
    assert_eq!(marks("<p></p>"), same(&[0, 3]));
    assert_eq!(marks("a<"), same(&[]));
    assert_eq!(marks("<1>"), same(&[]));
    assert_eq!(marks("<<a>"), same(&[1]));
    assert_eq!(marks("x <a>y <b>"), same(&[2, 7]));
}

#[test]
fn a_bracket_in_a_quoted_value_is_not_a_tag_start() {
    assert_eq!(marks("<p title=\"<base href='\">"), same(&[0]));
    assert_eq!(marks("<p title='<b>' id=\"<i>\"><u>"), same(&[0, 24]));
}

#[test]
fn a_bracket_among_attribute_names_is_visible_but_not_genuine() {
    assert_eq!(marks("<a <b>"), (vec![0, 3], vec![0]));
    assert_eq!(marks("<a x=<b>"), (vec![0, 5], vec![0]));
    assert_eq!(marks("<a<b>"), (vec![0, 2], vec![0]));
}

#[test]
fn comments_and_bogus_constructs_hide_their_brackets() {
    assert_eq!(marks("<!-- <a> --><b>"), same(&[12]));
    assert_eq!(marks("<!-- <a>"), same(&[]));
    assert_eq!(marks("<!x <a> y><b>"), same(&[10]));
    assert_eq!(marks("<?x <a> y><b>"), same(&[10]));
    assert_eq!(marks("</ x><a>"), same(&[5]));
    assert_eq!(marks("<!x <a>"), same(&[]));
    assert_eq!(marks("<!-->< a><b>"), same(&[9]));
}

#[test]
fn the_content_of_a_raw_text_element_is_not_markup_up_to_its_closer() {
    assert_eq!(marks("<script><a></script><b>"), same(&[0, 11, 20]));
    assert_eq!(marks("<textarea><b></textarea>"), same(&[0, 13]));
    assert_eq!(marks("<title><b></title><i>"), same(&[0, 10, 18]));
    assert_eq!(marks("<style><a></STYLE ><b>"), same(&[0, 10, 19]));
    assert_eq!(marks("<script></scripts><a></script>"), same(&[0, 21]));
}

#[test]
fn an_element_without_a_closer_is_walked_as_markup() {
    assert_eq!(marks("<script><a>"), same(&[0, 8]));
    assert_eq!(marks("<script><style><a>"), same(&[0, 8, 15]));
    assert_eq!(marks("<script><a><script><b>"), same(&[0, 8, 11, 19]));
    assert_eq!(marks("<script><a></script x><b>"), same(&[0, 11, 22]));
}

#[test]
fn a_tag_that_never_closes_ends_the_walk() {
    assert_eq!(marks("<a <b"), same(&[0]));
    assert_eq!(marks("<a x=\"<b>"), same(&[0]));
    assert_eq!(marks("<a><b <c"), same(&[0, 3]));
}
