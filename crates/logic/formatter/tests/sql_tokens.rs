//! How `sql::format` reads words, literals, operators and comments, compared on
//! its whole output. The quirks pinned here are what React shows today; a split
//! keeps them.

use logic_formatter::sql::format;

fn beautify(input: &str) -> String {
    format(input, "sql", 2)
}

#[test]
fn keywords_are_uppercased_and_other_words_are_kept() {
    assert_eq!(
        beautify("set Active = True nulls Last @Var #Tmp $1 a_Select selects Café Ünion"),
        "SET\n  Active = TRUE NULLS LAST @Var #Tmp $1 a_Select selects Café Ünion"
    );
    // A long s uppercases to `S`.
    assert_eq!(beautify("\u{17f}elect a"), "SELECT\n  a");
}

#[test]
fn string_literals_are_kept_whole() {
    assert_eq!(
        beautify("set 'John  Doe' 'it''s (select; from' '' '''' x"),
        "SET\n  'John  Doe' 'it''s (select; from' '' '''' x"
    );
    assert_eq!(beautify("set 'a, from "), "SET\n  'a, from");
    assert_eq!(beautify("set 'a'', b"), "SET\n  'a'', b");
    assert_eq!(beautify("set 'a\\' from"), "SET\n  'a\\'\nFROM");
}

#[test]
fn quoted_identifiers_are_kept_whole() {
    assert_eq!(
        beautify("set \"From, x\" `and  (` y"),
        "SET\n  \"From, x\" `and  (` y"
    );
    assert_eq!(beautify("set \"a, from"), "SET\n  \"a, from");
    assert_eq!(beautify("set `a, from"), "SET\n  `a, from");
    assert_eq!(beautify("set \"\"a``b"), "SET\n  \"\" a `` b");
}

#[test]
fn numbers_end_at_the_first_other_character() {
    assert_eq!(
        beautify("set 10 1.2.3 .5 1x a1 x .y 7."),
        "SET\n  10 1.2.3 .5 1 x a1 x.y 7."
    );
    // Only ASCII digits are numbers; others read as words.
    assert_eq!(beautify("set \u{663}a 3a"), "SET\n  \u{663}a 3 a");
}

#[test]
fn a_dot_joins_what_is_on_both_sides() {
    assert_eq!(beautify("set u . id, s.t.* ."), "SET\n  u.id, s.t.*.");
    assert_eq!(beautify("."), ".");
    assert_eq!(beautify("set u..v ..5"), "SET\n  u..v..5");
}

#[test]
fn operators_are_spaced() {
    assert_eq!(
        beautify("set a<=b>=c!=d==e<>f||g<h>i+j-k/l=m|n&o^p~q%r!s?t:u"),
        "SET\n  a <= b >= c != d == e <> f || g < h > i + j - k / l = m | n & o ^ p ~ q % r ! s ? t : u"
    );
    assert_eq!(
        beautify("set a<<b>>c&&d+=e*=f!"),
        "SET\n  a < < b > > c & & d + = e * = f !"
    );
}

// A line comment keeps its text, and the line break that ends it stays, so
// what follows on the next line is not commented out (#322).
#[test]
fn line_comments_end_at_the_newline() {
    assert_eq!(
        beautify("select a -- note, x\nfrom t"),
        "SELECT\n  a -- note, x\nFROM\n  t"
    );
    assert_eq!(beautify("set a -- c\nb"), "SET\n  a -- c\n  b");
    assert_eq!(beautify("-- c\nselect a"), "-- c\nSELECT\n  a");
    assert_eq!(beautify("set 1 - 2 -"), "SET\n  1 - 2 -");
    assert_eq!(beautify("set a --"), "SET\n  a --");
}

#[test]
fn block_comments_are_kept_whole() {
    assert_eq!(
        beautify("set /* from;  ( */ a /**/ b /*/ c */ d"),
        "SET\n  /* from;  ( */ a /**/ b /*/ c */ d"
    );
    assert_eq!(beautify("set 1 / 2 /"), "SET\n  1 / 2 /");
}

#[test]
fn a_block_comment_that_never_closes_is_one_token() {
    assert_eq!(beautify("set /*abc"), "SET\n  /*abc");
    assert_eq!(beautify("set /*from where"), "SET\n  /*from where");
    assert_eq!(beautify("set /*a"), "SET\n  /*a");
    assert_eq!(beautify("set /*"), "SET\n  /*");
    assert_eq!(beautify("set /*a*"), "SET\n  /*a*");
    assert_eq!(beautify("select /*abc"), "SELECT\n  /*abc");
}

#[test]
fn a_line_comment_ends_at_a_line_feed_only() {
    // SQLite keeps a bare CR inside the comment: `+ 2` is not code.
    assert_eq!(
        beautify("select 1 -- note\r+ 2"),
        "SELECT\n  1 -- note\r+ 2"
    );
    assert_eq!(
        beautify("select 1 -- note\r\n+ 2"),
        "SELECT\n  1 -- note\n  + 2"
    );
}
