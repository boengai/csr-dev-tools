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

// A line comment ends at the line break, and what follows starts a new line, so
// it is not commented out (#322).
#[test]
fn format_ends_a_line_comment_at_the_line_break() {
    assert_eq!(beautify("a // c\nb"), "a // c\nb");
    assert_eq!(beautify("//c \nb"), "//c \nb");
    assert_eq!(beautify("//c\t\nb"), "//c\t\nb");
    assert_eq!(beautify("x=1// c\ny=2"), "x=1// c\ny=2");
    assert_eq!(beautify("x=1// c\r\ny=2"), "x=1// c\ny=2");
    assert_eq!(
        beautify("function f(){// c\nreturn 1}"),
        "function f() {\n  // c\n  return 1\n}"
    );
    assert_eq!(beautify("a=1 // last"), "a=1 // last");
}

#[test]
fn format_keeps_a_template_literal_with_a_nested_template_whole() {
    let input = "x=`a ${ `}` + \"`\" }  b`;y=2";
    assert_eq!(beautify(input), input.replace(";y", ";\ny"));
    // A brace in a comment in a hole does not end the hole.
    let input = "u = `${ /* } */ `a  b` }`;";
    assert_eq!(beautify(input), input);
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
    // A comment still separates the tokens around it.
    assert_eq!(minify("a/*/ x */b/**/c"), "a b c");
    assert_eq!(minify("return/**/x"), "return x");
    assert_eq!(minify("a // c\nb"), "a b");
    assert_eq!(minify("a // c\u{2029}b"), "a b");
    assert_eq!(minify("a //"), "a");
    assert_eq!(minify("a /* never closed"), "a");
    assert_eq!(minify("a/*x*"), "a");
    assert_eq!(minify("a / b * c /"), "a / b * c /");
}

#[test]
fn minify_turns_each_run_of_whitespace_into_one_space() {
    assert_eq!(minify("var a = 1;\nvar b = 2;"), "var a = 1; var b = 2;");
    assert_eq!(minify("  a\r\n\r\n  b  "), "a b");
    assert_eq!(minify("a\t\tb"), "a b");
    // Every line break is one, `return\nx` too, and so are U+2028 and U+2029.
    assert_eq!(minify("return\u{2028}x"), minify("return\nx"));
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

// A string or template literal is copied as it is.
#[test]
fn minify_keeps_what_a_string_or_template_holds() {
    assert_eq!(minify("'a   b'"), "'a   b'");
    assert_eq!(minify("x = \"a    b\""), "x = \"a    b\"");
    assert_eq!(minify("`//x`\ny"), "`//x` y");
    assert_eq!(minify("`a/*b*/`"), "`a/*b*/`");
    assert_eq!(minify("u = `http://host`; v()"), "u = `http://host`; v()");
    assert_eq!(
        minify("u = `a\n  b  ${x  +  1}`;  v()"),
        "u = `a\n  b  ${x  +  1}`; v()"
    );
    assert_eq!(
        minify("u = `a ${ `}` /* x */ } b`; // gone\nv()"),
        "u = `a ${ `}` /* x */ } b`; v()"
    );
    assert_eq!(minify("x = `abc  d"), "x = `abc  d");
    // A brace in a comment in a hole does not end the hole.
    let source = "u = `${ /* } */ `a  b` }`; v()";
    assert_eq!(minify(source), source);
    let source = "u = `${ a // }\n `c  d` }`; v()";
    assert_eq!(minify(source), source);
}

#[test]
fn minify_returns_nothing_for_blank_input() {
    assert_eq!(minify(""), "");
    assert_eq!(minify(" \n "), "");
}
