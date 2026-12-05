//! A regular-expression literal that holds a tab is minified as written, not
//! with the tab made a space (#750). The minifier reads no other regex: a
//! literal with no tab is read as it always was.

use logic_formatter::js::minify;

#[test]
fn a_tab_in_a_regex_literal_is_kept() {
    assert_eq!(minify("x = /a\tb/;"), "x = /a\tb/;");
    assert_eq!(minify("/a\tb/.test(s)"), "/a\tb/.test(s)");
    assert_eq!(minify("x = /\t/g"), "x = /\t/g");
}

#[test]
fn the_flags_and_what_follows_are_minified_as_before() {
    assert_eq!(minify("a  =  /x\ty/gi  ;\n\tb"), "a = /x\ty/gi ; b");
    assert_eq!(minify("s.replace(/\t+/g,  ' ')"), "s.replace(/\t+/g, ' ')");
}

#[test]
fn a_regex_starts_where_a_slash_cannot_divide() {
    for before in [
        "(",
        ",",
        "=",
        ":",
        "[",
        "!",
        "&&",
        "||",
        "?",
        "{",
        "}",
        ";",
        "+",
        "-",
        "*",
        "%",
        "<",
        ">",
        "~",
        "^",
        "=>",
        "return",
        "typeof",
        "case",
        "instanceof",
        "in",
        "of",
        "new",
        "void",
        "delete",
        "throw",
        "else",
        "do",
        "yield",
        "await",
    ] {
        let source = format!("x {before} /a\tb/");
        assert_eq!(minify(&source), source, "{before}");
    }
    for source in [
        "x=/a\tb/",
        "(/a\tb/)",
        "[/a\tb/]",
        "!/a\tb/.test(s)",
        "a&&/a\tb/",
        "return/a\tb/",
        "{/a\tb/}",
    ] {
        assert_eq!(minify(source), source);
    }
}

#[test]
fn a_slash_that_divides_starts_no_regex() {
    // A tab between two divisions is a space, as it has always been.
    for before in [
        "a", "a1", "_", "$x", ")", "]", "1", "0.5", "'s'", "`t`", "\"s\"", "a.return", "xreturn",
        "/re/g",
    ] {
        assert_eq!(
            minify(&format!("{before} / b\t/ c")),
            format!("{before} / b / c"),
            "{before}"
        );
    }
}

#[test]
fn a_regex_with_no_tab_is_read_as_it_always_was() {
    assert_eq!(minify("x = /a  b/"), "x = /a b/");
    assert_eq!(minify("x = /a   b/g;  y"), "x = /a b/g; y");
    // The minifier still reads a comment or a quote in one.
    assert_eq!(minify("x = /[/*]/g; y /* c */ z"), "x = /[ z");
    assert_eq!(minify("x = /'/; y = 1"), "x = /'/; y = 1");
}

#[test]
fn a_slash_in_a_class_or_after_a_backslash_does_not_end_the_regex() {
    assert_eq!(minify("x = /[/]\t/;  y"), "x = /[/]\t/; y");
    assert_eq!(minify("x = /[\\]/]\t/;  y"), "x = /[\\]/]\t/; y");
    assert_eq!(minify("x = /a\\/\t/;  y"), "x = /a\\/\t/; y");
    assert_eq!(minify("x = /a\\\t/;  y"), "x = /a\\\t/; y");
    assert_eq!(minify("x = /[a\t]/;  y"), "x = /[a\t]/; y");
}

#[test]
fn a_literal_that_does_not_close_on_its_line_is_no_regex() {
    // Read as it always was: the tab is a space, like any other.
    for source in [
        "x = /a\tb",
        "x = /a\tb\nc/",
        "x = /a\\\n\tb/",
        "x = /[a\t/\n]",
        "x = /a\tb\n/ c",
        "x = /a\t\u{2028}/",
        "x = /a\t\u{2029}/",
        "x = /a\t\r/",
    ] {
        assert_eq!(
            minify(source),
            minify(&source.replace('\t', " ")),
            "{source:?}"
        );
    }
}

#[test]
fn a_comment_is_not_a_regex() {
    assert_eq!(minify("x = 1; //\t/\ny"), "x = 1; y");
    assert_eq!(minify("x = /*\t*/ 1"), "x = 1");
}

#[test]
fn a_string_or_template_holding_a_slash_and_a_tab_is_kept_as_before() {
    assert_eq!(minify("x = '/a\tb/'"), "x = '/a\tb/'");
    assert_eq!(minify("x = `/a\tb/`"), "x = `/a\tb/`");
}

#[test]
fn a_regex_after_a_regex_is_found() {
    assert_eq!(minify("a(/x\ty/, /z\tw/)"), "a(/x\ty/, /z\tw/)");
}

#[test]
fn a_long_run_of_openers_is_minified_in_bounded_time() {
    let source = "=/[".repeat(400_000);
    assert_eq!(minify(&source).len(), source.len());
    let with_tab = format!("\t{}", "(/[ ".repeat(200_000));
    let _ = minify(&with_tab);
}

#[test]
fn the_closing_slash_ends_the_literal_even_after_an_opener() {
    // The body ends in `(`, where a slash could start a regex: the closing one
    // does not, so the tab after `b` is code and becomes a space.
    assert_eq!(minify("a=/\t(/ b\t/"), "a=/\t(/ b /");
}
