//! Character references and URL schemes, which `decode_char_ref` and
//! `has_dangerous_scheme` read the way a browser does.

use crate::sanitize::{decode_char_ref, has_dangerous_scheme};

fn decode(text: &str, at: usize) -> (char, usize) {
    let chars: Vec<char> = text.chars().collect();
    decode_char_ref(&chars, at)
}

#[test]
fn a_decimal_reference_ends_at_its_semicolon() {
    assert_eq!(decode("&#65;x", 0), ('A', 5));
    assert_eq!(decode("&#65", 0), ('A', 4));
    assert_eq!(decode("&#6a", 0), ('\u{6}', 3));
    assert_eq!(decode("&#106;", 0), ('j', 6));
}

#[test]
fn a_hex_reference_takes_either_case_of_x_and_of_its_digits() {
    assert_eq!(decode("&#x41;", 0), ('A', 6));
    assert_eq!(decode("&#X4a;", 0), ('J', 6));
    assert_eq!(decode("&#x4A", 0), ('J', 5));
    assert_eq!(decode("&#x4Ag", 0), ('J', 5));
}

#[test]
fn leading_zeros_do_not_change_the_value() {
    assert_eq!(decode("&#0000000000000106;", 0), ('j', 19));
    assert_eq!(decode("&#x0000006A;", 0), ('j', 12));
}

#[test]
fn a_reference_is_read_where_it_starts() {
    assert_eq!(decode("ab&#65;c", 2), ('A', 7));
    assert_eq!(decode("ab&amp;c", 2), ('&', 7));
}

#[test]
fn a_reference_without_digits_is_a_lone_ampersand() {
    assert_eq!(decode("&#;", 0), ('&', 1));
    assert_eq!(decode("&#x;", 0), ('&', 1));
    assert_eq!(decode("&#g", 0), ('&', 1));
    assert_eq!(decode("&", 0), ('&', 1));
    assert_eq!(decode("a&", 1), ('&', 2));
}

#[test]
fn a_reference_with_no_char_becomes_the_replacement_char() {
    assert_eq!(decode("&#0;", 0), ('\u{FFFD}', 4));
    assert_eq!(decode("&#xD800;", 0), ('\u{FFFD}', 8));
    assert_eq!(decode("&#x110000;", 0), ('\u{FFFD}', 10));
    assert_eq!(decode("&#99999999999999999999;", 0), ('\u{FFFD}', 23));
    assert_eq!(decode("&#xFFFFFFFFFFFFFFFF;", 0), ('\u{FFFD}', 20));
    assert_eq!(decode("&#x10FFFF;", 0), ('\u{10FFFF}', 10));
}

#[test]
fn the_named_references_that_spell_a_scheme_are_decoded() {
    assert_eq!(decode("&Tab;", 0), ('\t', 5));
    assert_eq!(decode("&NewLine;", 0), ('\n', 9));
    assert_eq!(decode("&colon;", 0), (':', 7));
    assert_eq!(decode("&lpar;", 0), ('(', 6));
    assert_eq!(decode("&rpar;", 0), (')', 6));
    assert_eq!(decode("&amp;", 0), ('&', 5));
    assert_eq!(decode("&AMP;", 0), ('&', 5));
}

#[test]
fn another_name_is_a_lone_ampersand() {
    assert_eq!(decode("&lt;", 0), ('&', 1));
    assert_eq!(decode("&bogus;", 0), ('&', 1));
    assert_eq!(decode("&foo bar", 0), ('&', 1));
    assert_eq!(decode("&ampx;", 0), ('&', 1));
    assert_eq!(decode("&abcdefghijklmnop;", 0), ('&', 1));
}

#[test]
fn amp_without_a_semicolon_is_an_ampersand_unless_an_equals_sign_follows() {
    assert_eq!(decode("&amp", 0), ('&', 4));
    assert_eq!(decode("&AMP ", 0), ('&', 4));
    assert_eq!(decode("&amp x", 0), ('&', 4));
    assert_eq!(decode("&amp=", 0), ('&', 1));
    assert_eq!(decode("&AMP=1", 0), ('&', 1));
}

#[test]
fn a_scheme_is_read_through_whitespace_case_and_controls() {
    for value in [
        "javascript:alert(1)",
        "JaVaScRiPt:x",
        " javascript:x",
        "\u{1}\u{2} \tjavascript:x",
        "java\tscr\nip\rt:x",
        "vbscript:x",
        "VBSCRIPT:x",
        "data:text/html,x",
        "DATA:x",
        "data:",
    ] {
        assert!(has_dangerous_scheme(value, false), "{value:?}");
    }
}

#[test]
fn a_value_that_is_not_one_of_the_three_schemes_is_safe() {
    for value in [
        "",
        " ",
        "https://a.test",
        "javascript",
        "javascrip:x",
        "xjavascript:x",
        "x data:y",
        "database:x",
        "datax:y",
        "dat",
        "vbscript",
        "/data:x",
        "\u{a0}data:x",
        "java script:x",
        "&#106;avascript:x",
    ] {
        assert!(!has_dangerous_scheme(value, false), "{value:?}");
    }
}

#[test]
fn the_scheme_must_be_the_start_of_the_value() {
    assert!(!has_dangerous_scheme("a javascript:x", false));
    assert!(!has_dangerous_scheme("#javascript:x", false));
}

#[test]
fn references_are_decoded_only_when_the_value_is_an_attribute() {
    for value in [
        "&#106;avascript:x",
        "&#x6A;avascript:x",
        "java&#115;cript:x",
        "javascript&colon;x",
        "javascript&#58;x",
        "javascript&#x3a;x",
        "&#9;javascript:x",
        "java&Tab;script:x",
        "java&NewLine;script:x",
        "&#32;javascript:x",
        "&#0000000106;avascript:x",
        "data&colon;x",
        "&amp;",
    ] {
        let dangerous = value != "&amp;";
        assert_eq!(has_dangerous_scheme(value, true), dangerous, "{value:?}");
        assert!(!has_dangerous_scheme(value, false), "{value:?}");
    }
}

#[test]
fn a_reference_that_decodes_to_an_ampersand_is_one_char() {
    assert!(!has_dangerous_scheme("&amp;data:x", true));
    assert!(!has_dangerous_scheme("&amp;data:x", false));
    assert!(!has_dangerous_scheme("&data:x", false));
}

#[test]
fn only_the_first_eleven_chars_after_the_controls_matter() {
    let long = format!("javascript:{}", "a".repeat(100_000));
    assert!(has_dangerous_scheme(&long, true));
    let blanks = format!("{}javascript:x", " ".repeat(100_000));
    assert!(has_dangerous_scheme(&blanks, true));
    let refs = format!("{}data:x", "&#9;".repeat(50_000));
    assert!(has_dangerous_scheme(&refs, true));
    assert!(!has_dangerous_scheme(
        &format!("a{}", "&#9;".repeat(50_000)),
        true
    ));
}

#[test]
fn the_passes_may_make_the_text_four_times_as_long_and_no_more() {
    use crate::sanitize::{MAX_GROWTH, grew_too_much};
    assert_eq!(MAX_GROWTH, 4);
    assert!(!grew_too_much(0, 0));
    assert!(grew_too_much(0, 1));
    assert!(!grew_too_much(10, 0));
    assert!(!grew_too_much(10, 10));
    assert!(!grew_too_much(10, 39));
    assert!(!grew_too_much(10, 40));
    assert!(grew_too_much(10, 41));
    assert!(grew_too_much(10, 400));
    assert!(!grew_too_much(usize::MAX, usize::MAX));
}

#[test]
fn a_text_element_full_of_brackets_grows_by_the_bound_and_is_kept() {
    // Each `<` is four chars as `&lt;`: the worst growth there is.
    let input = format!("<textarea>{}</textarea>", "<".repeat(1000));
    let out = crate::sanitize::sanitize_html(&input);
    assert_eq!(out, format!("<textarea>{}</textarea>", "&lt;".repeat(1000)));
    assert!(out.len() <= input.len() * 4);
}

#[test]
fn a_pass_that_never_settles_or_grows_too_much_leaves_the_text_escaped() {
    use crate::sanitize::settle;
    // A pass that settles ends the loop with its own output.
    assert_eq!(settle("<a>", 8, |_| "x".to_string()), "x");
    assert_eq!(settle("<a>", 8, str::to_string), "<a>");
    // One that changes the text every time is not trusted: the last text that
    // was kept is written with its brackets escaped, after `max_passes` passes.
    let flips = |text: &str| {
        if text.ends_with('!') {
            text.trim_end_matches('!').into()
        } else {
            format!("{text}!")
        }
    };
    assert_eq!(settle("<a>", 3, flips), "&lt;a>!");
    assert_eq!(settle("<a>", 0, flips), "&lt;a>");
    // One that grows past four times the input is not kept, even on its first
    // pass: the text before it is escaped.
    let quintuples = |text: &str| text.repeat(5);
    assert_eq!(settle("<a>", 8, quintuples), "&lt;a>");
    // Four times as long is the most there can be.
    let quadruples = |text: &str| {
        if text.len() < 12 {
            format!("{text}{text}{text}{text}")
        } else {
            text.to_string()
        }
    };
    assert_eq!(settle("<a>", 8, quadruples), "<a><a><a><a>");
    let one_more = |text: &str| {
        if text.len() < 12 {
            format!("{text}{text}{text}{text}x")
        } else {
            text.to_string()
        }
    };
    assert_eq!(settle("<a>", 8, one_more), "&lt;a>");
}
