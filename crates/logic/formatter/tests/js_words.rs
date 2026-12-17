//! The words and characters that decide whether a `/` starts a regular
//! expression or divides (#785): member names, keywords, `of`, `await`,
//! a BOM, numbers, names beyond ASCII, and each opener and operand. A tab is
//! the probe: the tab inside a regex is kept, one around a division is a space.

use logic_formatter::js::minify;

/// The source is a regex that holds a tab: it comes out as it went in, with a
/// line break a space.
fn kept(source: &str) {
    assert_eq!(minify(source), source.replace('\n', " "), "{source:?}");
}

/// The source divides: its tabs and line breaks are whitespace, and become a
/// space each.
fn divides(source: &str) {
    let spaced = source.replace(['\t', '\n'], " ");
    assert_eq!(minify(source), spaced.replace("  ", " "), "{source:?}");
}

#[test]
fn a_word_after_a_dot_is_a_member_whatever_separates_them() {
    divides("x.return /2\t/3");
    divides("x. return /2\t/3");
    divides("x .return /2\t/3");
    divides("x.\n return /2\t/3");
    divides("x?.return /2\t/3");
    divides("x.await /2\t/3");
    divides("x.typeof /2\t/3");
    // Devin, #764 round 3: with the dot apart, the divisor's string was read
    // from its middle.
    assert_eq!(
        minify("obj. return / \"\t/\".length /* c */ ; y"),
        "obj. return / \"\t/\".length ; y"
    );
    // A spread is no member.
    kept("f(...await /a\tb/)");
    kept("[.../a\tb/.exec(s)]");
    // `a?.5:/b/` is a conditional, not an optional chain.
    kept("x = a?.5:/a\tb/");
}

#[test]
fn a_keyword_before_a_regex_is_a_keyword_only_as_a_word() {
    for word in [
        "return",
        "typeof",
        "instanceof",
        "in",
        "new",
        "delete",
        "void",
        "throw",
        "case",
        "do",
        "else",
        "yield",
        "await",
    ] {
        kept(&format!("{word} /a\tb/"));
        kept(&format!("{word}/a\tb/"));
        divides(&format!("{word}x / 2\t/ 3"));
        divides(&format!("x{word} / 2\t/ 3"));
        divides(&format!("{word}1 / 2\t/ 3"));
        divides(&format!("{word}é / 2\t/ 3"));
    }
}

#[test]
fn of_is_a_keyword_between_a_name_and_an_expression_in_a_for_head() {
    kept("for (const x of /a\tb/.exec(s)) use(x)");
    kept("for (x of /a\tb/.exec(s)) use(x)");
    kept("for (const [a, b] of /a\tb/.exec(s)) use(x)");
    // Devin, #764 round 2: the closing slash of `/a+/` started a regex that took a string's quote.
    assert_eq!(
        minify("for (const match of /a+/.exec(\t'a/b//c')) use(match);"),
        "for (const match of /a+/.exec( 'a/b//c')) use(match);"
    );
    // Anywhere else it is a name.
    divides("of / 2\t/ 3");
    divides("x = of / 2\t/ 3");
    divides("f(of / 2\t/ 3)");
    divides("for (x = of / 2\t/ 3;;) y");
    divides("for (f(of / 2\t/ 3);;) y");
    assert_eq!(minify("of / '\t/'.length"), "of / '\t/'.length");
}

#[test]
fn await_and_yield_are_always_the_keyword() {
    kept("async function f() { return await /a\tb/.test(s) }");
    kept("function* g() { yield /a\tb/.test(s) }");
    kept("function* g() { yield* /a\tb/.exec(s) }");
    kept("await /a\tb/.test(s)");
    // It is no head: the parenthesis after it is a group, not a `for` head.
    divides("x = await (a)\t/ 2\t/ 3");
    divides("x = await (a)\t/ 2\t/ 3".replace("x = ", "").as_str());
    // Used as a name in a script, the `/` after one is read as the start of a
    // regex (documented): a tab in what it takes stays a tab.
    kept("await / 2\t/ 3");
    kept("yield / 2\t/ 3");
}

#[test]
fn a_bom_is_whitespace_to_the_tokens_and_is_copied() {
    // Devin, #764 round 3: the BOM was read as part of the keyword after it.
    kept("\u{feff}throw /a\tb/.exec(s)");
    kept("x\u{feff}= \u{feff}/a\tb/");
    assert_eq!(
        minify("\u{feff}throw /\\(/.exec(\"(\t/\t\").input;"),
        "\u{feff}throw /\\(/.exec(\"(\t/\t\").input;"
    );
    divides("x\u{feff}/ 2\t/ 3");
    // Other whitespace of the Unicode tables separates tokens, and is one space.
    assert_eq!(minify("return\u{a0}/a\tb/"), "return /a\tb/");
    assert_eq!(minify("x\u{2003}/ 2\t/ 3"), "x / 2 / 3");
}

#[test]
fn a_number_takes_its_dot_and_its_exponent() {
    divides("1.5 / 2\t/ 3");
    divides("1. / 2\t/ 3");
    divides("1e+3 / 2\t/ 3");
    divides("1E-3 / 2\t/ 3");
    divides("0xE+1 / 2\t/ 3");
    divides("1_000n / 2n\t/ 3n");
    divides("1..toString() / 2\t/ 3");
    divides(".5 / 2\t/ 3");
    divides("x = a.b.c[0].d / 2\t/ 3");
}

#[test]
fn a_name_may_hold_non_ascii_characters_and_an_escape() {
    divides("é / 2\t/ 3");
    divides("日本語 / 2\t/ 3");
    divides("x = a\u{200c}b / 2\t/ 3");
    divides("\\u0061 / 2\t/ 3");
    divides("this.#x / 2\t/ 3");
    divides("#x in o ? 1 : 2 / 2\t/ 3");
}

#[test]
fn a_regex_follows_each_opener_and_a_division_follows_each_operand() {
    for before in [
        "(", ",", "=", ":", "[", "!", "&&", "||", "??", "?", "{", ";", "+", "-", "*", "%", "<",
        ">", "~", "^", "=>", "==", "===", "!==", "+=", "-=", "**", "<<", ">>", ">>>", "&", "|",
        "/=", "&&=", "??=", "...", "...[",
    ] {
        kept(&format!("x {before} /a\tb/"));
    }
    for before in [
        "a", "a1", "_", "$x", ")", "]", "1", "0.5", "'s'", "`t`", "\"s\"", "/re/g", "/re/", "this",
        "null", "true", "super", "x.y", "x[0]", "x()", "x?.y",
    ] {
        divides(&format!("{before} / b\t/ c"));
    }
}
