use super::*;

fn named(text: &str) -> String {
    encode(text, EncodeMode::Named).unwrap()
}

fn numeric(text: &str) -> String {
    encode(text, EncodeMode::Numeric).unwrap()
}

fn decoded(text: &str) -> String {
    decode(text).unwrap()
}

#[test]
fn the_markup_characters_are_encoded_as_names() {
    assert_eq!(named("<div>"), "&lt;div&gt;");
    assert_eq!(named("a & b"), "a &amp; b");
    assert_eq!(named("\"hello\""), "&quot;hello&quot;");
}

#[test]
fn a_single_quote_is_a_number_even_in_named_mode() {
    assert_eq!(named("it's"), "it&#39;s");
}

#[test]
fn every_character_of_the_table_has_its_name() {
    for &(char, entity) in &NAMED {
        assert_eq!(named(&char.to_string()), entity);
    }
    assert_eq!(named("©"), "&copy;");
    assert_eq!(named("\u{a0}"), "&nbsp;");
}

#[test]
fn numeric_mode_writes_a_number_for_each_character_it_escapes() {
    assert_eq!(numeric("<"), "&#60;");
    assert_eq!(numeric("©"), "&#169;");
    assert_eq!(numeric("&\"'>"), "&#38;&#34;&#39;&#62;");
}

#[test]
fn a_character_outside_the_table_is_a_number_in_both_modes() {
    assert_eq!(named("é"), "&#233;");
    assert_eq!(numeric("é"), "&#233;");
}

#[test]
fn a_code_point_past_u_ffff_is_one_number() {
    assert_eq!(numeric("\u{1F600}"), "&#128512;");
    assert_eq!(named("\u{10ffff}"), "&#1114111;");
}

#[test]
fn ascii_that_is_no_markup_is_left_as_it_is() {
    assert_eq!(named("hello world"), "hello world");
    assert_eq!(numeric("a\tb\n~`/"), "a\tb\n~`/");
    assert_eq!(named("\u{7f}"), "\u{7f}");
}

#[test]
fn the_first_character_past_ascii_is_escaped() {
    assert_eq!(named("\u{80}"), "&#128;");
}

#[test]
fn no_text_is_not_encoded() {
    assert_eq!(encode("", EncodeMode::Named), Err(EmptyInput));
    assert_eq!(encode("", EncodeMode::Numeric), Err(EmptyInput));
    assert_eq!(EmptyInput.to_string(), "Empty input");
}

#[test]
fn names_decode() {
    assert_eq!(decoded("&lt;div&gt;"), "<div>");
    for &(char, entity) in &NAMED {
        assert_eq!(decoded(entity), char.to_string());
    }
}

#[test]
fn a_name_that_is_not_in_the_table_decodes_as_itself() {
    for text in ["&apos;", "&AMP;", "&nbsp", "&unknown;", "&;"] {
        assert_eq!(decoded(text), text);
    }
}

#[test]
fn numbers_decode_in_decimal_and_in_hex() {
    assert_eq!(decoded("&#60;div&#62;"), "<div>");
    assert_eq!(decoded("&#x3C;div&#x3E;"), "<div>");
    assert_eq!(decoded("&#x3c;&#x3C;"), "<<");
    assert_eq!(decoded("&#000065;&#x000041;"), "AA");
}

#[test]
fn names_and_numbers_decode_together() {
    assert_eq!(decoded("&amp; &#60; &copy;"), "& < ©");
}

#[test]
fn plain_text_is_left_as_it_is() {
    assert_eq!(decoded("hello world"), "hello world");
}

#[test]
fn no_text_is_not_decoded() {
    assert_eq!(decode(""), Err(EmptyInput));
}

#[test]
fn the_names_go_in_the_tables_order_so_an_ampersand_goes_first() {
    assert_eq!(decoded("&amp;lt;"), "<");
    // A match is not read again, so `&amp;amp;` is `&amp;` and the pass is done with it.
    assert_eq!(decoded("&amp;amp;lt;"), "&amp;lt;");
    assert_eq!(decoded("&amp;#39;"), "'");
}

#[test]
fn what_a_pass_leaves_is_read_by_the_next() {
    assert_eq!(decoded("&amp;#65;"), "A");
    assert_eq!(decoded("&amp;#x41;"), "A");
    assert_eq!(decoded("&#38;#x41;"), "A");
    assert_eq!(decoded("&#x26;#65;"), "&#65;");
}

#[test]
fn what_a_match_leaves_is_not_read_again_by_its_own_pass() {
    assert_eq!(decoded("&#38;#65;"), "&#65;");
    assert_eq!(decoded("&#x26;#x41;"), "&#x41;");
}

#[test]
fn text_that_is_not_a_number_is_kept() {
    for text in [
        "&#65", "&#;", "&#x;", "&#X41;", "&# 65;", "&#-65;", "&#6.5;", "&#xx41;", "&#65 ;",
    ] {
        assert_eq!(decoded(text), text);
    }
    assert_eq!(decoded("&#65;;"), "A;");
    assert_eq!(decoded("&#&#65;;"), "&#A;");
}

#[test]
fn a_number_is_its_low_16_bits_as_one_code_unit() {
    assert_eq!(decoded("&#65601;"), "A");
    assert_eq!(decoded("&#65536;"), "\u{0}");
    assert_eq!(decoded("&#128512;"), "\u{f600}");
    assert_eq!(decoded("&#x1F600;"), "\u{f600}");
    assert_eq!(decoded("&#x10041;"), "A");
}

#[test]
fn two_surrogates_one_after_the_other_make_a_character() {
    assert_eq!(decoded("&#55357;&#56832;"), "\u{1f600}");
    assert_eq!(decoded("&#xD83D;&#xDE00;"), "\u{1f600}");
    assert_eq!(decoded("&#55357;&amp;#56832;"), "\u{1f600}");
}

#[test]
fn a_surrogate_alone_is_the_replacement_character() {
    assert_eq!(decoded("&#55357;"), "\u{fffd}");
    assert_eq!(decoded("&#xDFFF;"), "\u{fffd}");
    assert_eq!(decoded("&#56832;&#55357;"), "\u{fffd}\u{fffd}");
    assert_eq!(decoded("&#55357;a&#56832;"), "\u{fffd}a\u{fffd}");
    assert_eq!(decoded("😀&#55357;"), "😀\u{fffd}");
}

#[test]
fn a_decimal_number_is_a_double_before_it_is_a_unit() {
    // 2^53 + 1 is not a double: it is 2^53, which has no low bits.
    assert_eq!(decoded("&#9007199254740993;"), "\u{0}");
    // 2^53 + 3 is between two doubles, and goes to the even one, 2^53 + 4.
    assert_eq!(decoded("&#9007199254740995;"), "\u{4}");
    assert_eq!(decoded("&#9007199254740991;"), "\u{ffff}");
}

#[test]
fn a_number_too_long_for_a_double_is_zero() {
    assert_eq!(decoded(&format!("&#{};", "9".repeat(309))), "\u{0}");
    assert_eq!(decoded(&format!("&#x{};", "F".repeat(256))), "\u{0}");
    assert_eq!(decoded(&format!("&#x{}41;", "0".repeat(300))), "A");
}

#[test]
fn a_hex_number_is_the_nearest_double_before_it_is_a_unit() {
    // 2^53 + 1 is a tie, and goes to the even double, 2^53.
    assert_eq!(decoded("&#x20000000000001;"), "\u{0}");
    // 2^53 + 3 is a tie, and goes to the even double, 2^53 + 4.
    assert_eq!(decoded("&#x20000000000003;"), "\u{4}");
    // Above 2^54 the doubles are 4 apart: 2^54 + 5 goes down, to 2^54 + 4.
    assert_eq!(decoded("&#x40000000000005;"), "\u{4}");
    // 2^54 + 6 is the tie between 2^54 + 4 and 2^54 + 8, and the even one is 8.
    assert_eq!(decoded("&#x40000000000006;"), "\u{8}");
    assert_eq!(decoded("&#x40000000000009;"), "\u{8}");
    assert_eq!(decoded("&#x1FFFFFFFFFFFFF;"), "\u{ffff}");
}
