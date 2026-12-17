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
    let source = "=/[".repeat(20_000);
    assert_eq!(minify(&source).len(), source.len());
    let with_tab = format!("\t{}", "(/[ ".repeat(10_000));
    let _ = minify(&with_tab);
}

#[test]
fn the_closing_slash_ends_the_literal_even_after_an_opener() {
    // The body ends in `(`, where a slash could start a regex: the closing one
    // does not, so the tab after `b` is code and becomes a space.
    assert_eq!(minify("a=/\t(/ b\t/"), "a=/\t(/ b /");
}

#[test]
fn a_comment_after_a_regex_with_no_tab_is_removed_as_it_was() {
    // The closing slash of `/\d+/` follows a `+`, where a slash could start a
    // regex: it must not, or the tab before the comment ends a literal that
    // takes the comment's first slash.
    assert_eq!(
        minify("s.replace(/\\d+/g, '')\t// c\nnext()"),
        "s.replace(/\\d+/g, '') next()"
    );
    assert_eq!(minify("x = /a*/\t// c\nb"), "x = /a*/ b");
}

#[test]
fn a_comment_after_a_division_is_removed_as_it_was() {
    assert_eq!(minify("i++ / 2\t// half\nz()"), "i++ / 2 z()");
    assert_eq!(minify("i-- / 2\t/* half */ z()"), "i-- / 2 z()");
    assert_eq!(minify("y = x / 2\t// half\nz()"), "y = x / 2 z()");
}

#[test]
fn a_slash_after_a_postfix_operator_divides_and_after_a_prefix_one_starts_a_regex() {
    assert_eq!(minify("x = i++ /2\t/3"), "x = i++ /2 /3");
    assert_eq!(minify("x = i + /a\tb/"), "x = i + /a\tb/");
}

#[test]
fn a_slash_after_a_closing_brace_divides() {
    assert_eq!(minify("x = {}/2\t/3"), "x = {}/2 /3");
}

#[test]
fn a_regex_that_a_comment_touches_is_read_and_then_the_comment() {
    // The closing slash is the regex's: what follows it is a division, or a comment.
    assert_eq!(minify("x = /a\t//c\nb"), "x = /a\t//c b");
    assert_eq!(
        minify("const re = /a\tb//* note */; re.test(s)"),
        "const re = /a\tb/ ; re.test(s)"
    );
    assert_eq!(minify("x = /a\t///c\ny"), "x = /a\t/ y");
}

#[test]
fn a_regex_after_a_spread_of_await_is_read_but_after_a_dot_it_is_a_member() {
    assert_eq!(minify("f(...await /a\tb/)"), "f(...await /a\tb/)");
    assert_eq!(minify("x.await /a\tb/"), "x.await /a b/");
}

#[test]
fn the_closing_slash_of_a_regex_with_no_tab_does_not_start_another() {
    // `+` before the closing slash is where a slash could start a regex; the
    // tab and the slash after it would then be read as one with a tab in it.
    assert_eq!(minify("x = /a+/\t/ 2"), "x = /a+/ / 2");
    assert_eq!(minify("x = /a+/g\t/ 2"), "x = /a+/g / 2");
}

#[test]
fn a_name_that_is_a_keyword_elsewhere_divides_and_a_spread_starts_a_regex() {
    assert_eq!(minify("of / '\t/'.length"), "of / '\t/'.length");
    assert_eq!(minify("x = of /2\t/3"), "x = of /2 /3");
    assert_eq!(minify("[.../a\tb/.exec(s)]"), "[.../a\tb/.exec(s)]");
    assert_eq!(minify("x.y /2\t/3"), "x.y /2 /3");
}

#[test]
fn a_name_with_a_letter_beyond_ascii_is_a_name() {
    assert_eq!(minify("x = é /2\t/3"), "x = é /2 /3");
    assert_eq!(minify("x = return /a\tb/"), "x = return /a\tb/");
    assert_eq!(minify("x = éreturn /2\t/3"), "x = éreturn /2 /3");
}
