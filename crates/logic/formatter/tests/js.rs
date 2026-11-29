//! `js::format` and `js::minify`, compared on their whole output. The quirks
//! pinned here are what React shows today; a split keeps them.

use logic_formatter::js::{format, minify};

fn beautify(input: &str) -> String {
    format(input, 2, false)
}

#[test]
fn format_breaks_after_braces_and_semicolons() {
    assert_eq!(
        beautify("function foo(){return 1}"),
        "function foo() {\n  return 1\n}"
    );
    assert_eq!(
        beautify("a{b{c;d}e}f"),
        "a {\n  b {\n    c;\n    d\n  }\n  e\n}\nf"
    );
}

#[test]
fn format_indents_with_the_width_it_is_given_or_one_tab() {
    assert_eq!(format("a{b}", 4, false), "a {\n    b\n}");
    assert_eq!(format("a{b{c;d}}", 0, false), "a {\nb {\nc;\nd\n}\n}");
    assert_eq!(
        format("a{b{c}d}", 4, true),
        "a {\n\tb {\n\t\tc\n\t}\n\td\n}"
    );
}

#[test]
fn format_skips_blanks_around_the_breaks_it_makes() {
    assert_eq!(
        beautify("a{ \t\r\n b; \t\r\n c} \t\r\n d"),
        "a {\n  b;\n  c\n}\nd"
    );
    // The space typed before a brace stays beside the one the brace adds.
    assert_eq!(beautify("if (a) {b}"), "if (a)  {\n  b\n}");
}

#[test]
fn format_adds_no_line_between_a_semicolon_and_a_brace() {
    assert_eq!(beautify("{a;}"), " {\n  a;\n}");
    assert_eq!(beautify("a{b; }"), "a {\n  b;\n}");
    assert_eq!(beautify("a;"), "a;");
}

#[test]
fn format_closes_more_braces_than_were_opened() {
    assert_eq!(beautify("}}x{y"), "\n}\n}\nx {\n  y");
}

#[test]
fn format_collapses_blanks_to_one_space() {
    assert_eq!(beautify(" \n\r\t a \t\r\n  b  "), "a b");
    // Only these four are blanks; a no-break space is copied.
    assert_eq!(
        beautify("a\u{a0}\u{a0}b\u{c}\u{c}c"),
        "a\u{a0}\u{a0}b\u{c}\u{c}c"
    );
    // The end is still trimmed of any Unicode whitespace.
    assert_eq!(beautify("a\u{a0}"), "a");
}

#[test]
fn format_copies_strings_unread() {
    assert_eq!(
        beautify("'{;}  //' \"/* }  \\\" \" `a\n{`"),
        "'{;}  //' \"/* }  \\\" \" `a\n{`"
    );
    assert_eq!(beautify("'a\\'{';x"), "'a\\'{';\nx");
    assert_eq!(beautify("x'{a;b"), "x'{a;b");
    assert_eq!(beautify("'a\\"), "'a\\");
    assert_eq!(beautify("'a'{"), "'a' {");
}

#[test]
fn format_copies_comments_unread() {
    assert_eq!(beautify("a /*{;  }*/ b"), "a /*{;  }*/ b");
    assert_eq!(beautify("/* {;  "), "/* {;");
    assert_eq!(beautify("/*/ {x */{"), "/*/ {x */ {");
    assert_eq!(beautify("// {;  }"), "// {;  }");
    assert_eq!(beautify("a / b * c /"), "a / b * c /");
}

// A line comment's newline becomes a space, so the next line is commented out.
#[test]
fn format_joins_the_line_after_a_line_comment_onto_it() {
    assert_eq!(beautify("a // c\nb"), "a // c b");
    // No space is added after a comment that already ends in a blank.
    assert_eq!(beautify("//c \nb"), "//c b");
    assert_eq!(beautify("//c\t\nb"), "//c\tb");
}

#[test]
fn format_returns_nothing_for_blank_input() {
    assert_eq!(beautify(""), "");
    assert_eq!(beautify(" \n\t "), "");
}

#[test]
fn minify_strips_both_kinds_of_comment() {
    assert_eq!(
        minify("var a = 1; // comment\nvar b = 2;"),
        "var a = 1; var b = 2;"
    );
    assert_eq!(minify("/* block */var a = 1;"), "var a = 1;");
    assert_eq!(minify("a/*/ x */b/**/c"), "abc");
    assert_eq!(minify("a //"), "a");
    assert_eq!(minify("a /* never closed"), "a");
    assert_eq!(minify("a/*x*"), "a");
    assert_eq!(minify("a / b * c /"), "a / b * c /");
}

#[test]
fn minify_turns_newlines_into_spaces_and_collapses_spaces() {
    assert_eq!(minify("var a = 1;\nvar b = 2;"), "var a = 1; var b = 2;");
    assert_eq!(minify("  a\r\n\r\n  b  "), "a b");
    // A tab is kept.
    assert_eq!(minify("a\t\tb"), "a\t\tb");
}

#[test]
fn minify_keeps_comment_marks_inside_quotes() {
    assert_eq!(
        minify("var url = \"http://example.com\";"),
        "var url = \"http://example.com\";"
    );
    assert_eq!(
        minify("var s = '/* not a comment */';"),
        "var s = '/* not a comment */';"
    );
    assert_eq!(minify("'a\\'//x' \"\\\"/*y*/\""), "'a\\'//x' \"\\\"/*y*/\"");
    assert_eq!(minify("'a\n//b'"), "'a\n//b'");
    assert_eq!(minify("\"//ab\\"), "\"//ab\\");
    assert_eq!(minify("'a'//b"), "'a'");
}

// Spaces are collapsed after the strings are copied, so theirs collapse too,
// and a template literal is not read as a string at all.
#[test]
fn minify_changes_what_a_string_or_template_holds() {
    assert_eq!(minify("'a   b'"), "'a b'");
    assert_eq!(minify("`//x`\ny"), "` y");
    assert_eq!(minify("`a/*b*/`"), "`a`");
}

#[test]
fn minify_returns_nothing_for_blank_input() {
    assert_eq!(minify(""), "");
    assert_eq!(minify(" \n "), "");
}
