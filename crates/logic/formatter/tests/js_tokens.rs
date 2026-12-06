//! Whether a `/` starts a regular expression or divides is read from the last
//! token, as a JavaScript engine reads it (#785), not from the text before it.
//! A tab is the probe: the tab inside a regex is kept, one around a division is
//! a space (like any other whitespace).

use std::time::{Duration, Instant};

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
fn a_paren_that_closes_a_control_head_is_followed_by_a_regex() {
    kept("if (x) /a\tb/.test(y)");
    kept("while (x) /a\tb/.test(y)");
    kept("for (;;) /a\tb/.test(y)");
    kept("for (a of b) /a\tb/.test(y)");
    kept("for await (a of b) /a\tb/.test(y)");
    kept("with (o) /a\tb/.test(y)");
    kept("if (x) y(); else if (z) /a\tb/.test(y)");
    // Devin, #764: `if (ready) /.../.test(<TAB>'a/b//c')` read as a spread of a regex.
    assert_eq!(
        minify("if (ready) /.../.test(\t'a/b//c');"),
        "if (ready) /.../.test( 'a/b//c');"
    );
}

#[test]
fn any_other_paren_ends_an_expression_that_a_slash_divides() {
    divides("f(x) / 2\t/ 3");
    divides("(a + b) / 2\t/ 3");
    divides("x = (a)\t/ 2\t/ 3");
    divides("f(if) / 2\t/ 3");
    divides("a.if(x) / 2\t/ 3");
    // A `while` after a `do` body is a head too, and a name called `for` is not one.
    divides("x.for(a) / 2\t/ 3");
}

#[test]
fn a_brace_that_closes_a_block_is_followed_by_a_regex() {
    kept("if (x) {}\n/a\tb/.test(y)");
    kept("function f() {}\n/a\tb/.test(y)");
    kept("async function f() {}\n/a\tb/.test(y)");
    kept("class A {}\n/a\tb/.test(y)");
    kept("class A extends B {}\n/a\tb/.test(y)");
    kept("try {} catch (e) {}\n/a\tb/.test(y)");
    kept("try {} finally {}\n/a\tb/.test(y)");
    kept("if (x) {} else {}\n/a\tb/.test(y)");
    kept("do {} while (x)\n/a\tb/.test(y)");
    kept("{}\n/a\tb/.test(y)");
    kept("{ a: 1 }\n/a\tb/.test(y)");
    kept("switch (x) { case 1: {} }\n/a\tb/.test(y)");
    kept("function f(a = {}) {}\n/a\tb/.test(y)");
    kept("x = () => {}\n/a\tb/.test(y)");
    // A `}` with no `{` before it.
    kept("}}}/a\tb/");
}

#[test]
fn a_brace_that_closes_an_object_or_an_expression_body_is_divided() {
    divides("x = {}/2\t/3");
    divides("x = {a: {}}/2\t/3");
    divides("x = [{}]\t/ 2");
    divides("f({})\t/ 2\t/ 3");
    divides("x = function () {} / 2\t/ 3");
    divides("x = function f(a = {}) {} / 2\t/ 3");
    divides("x = class {} / 2\t/ 3");
    divides("x = (function () {})\t/ 2\t/ 3");
    divides("return {} / 2\t/ 3");
    divides("x = {a: function () {}} / 2\t/ 3");
    divides("x = {a: 1,\tb: {c: 2}}.b / 2\t/ 3");
    // A property called `class` or `function` is no body.
    divides("x = {class: 1} / 2\t/ 3");
    divides("x = {function: 1, class: 2} / 2\t/ 3");
    divides("x = {a: 1}\t/ 2\t/ 3");
}

#[test]
fn a_postfix_operator_ends_an_operand_and_a_prefix_one_does_not() {
    divides("i++ / 2\t/ 3");
    divides("i-- / 2\t/ 3");
    divides("a[0]++ / 2\t/ 3");
    divides("(a)++ / 2\t/ 3");
    kept("x = ++/a\tb/.lastIndex");
    kept("x = !/a\tb/.test(s)");
    kept("x = + /a\tb/.test(s)");
    kept("x = typeof /a\tb/");
    // Devin, #764 round 3: the longest token wins, so `i+++ /a/` is `i++`, `+`, a regex.
    kept("i+++ /a\tb/.test(s)");
    kept("i--- /a\tb/.test(s)");
    kept("x = i++ + /a\tb/.test(s)");
    divides("i++ /2\t/3");
}

#[test]
fn a_template_literal_is_an_operand_whatever_it_holds() {
    divides("x = `a` / 2\t/ 3");
    divides("x = `a${b}c` / 2\t/ 3");
    divides("x = `a${`b${c}`}` / 2\t/ 3");
    divides("x = `${ '}' }` / 2\t/ 3");
    divides("x = `${ {a: 1}.a }` / 2\t/ 3");
    kept("x = `a${b}` + /a\tb/");
    kept("x = `a`, /a\tb/");
    // The text of a template, holes included, is copied as written.
    kept("x = `${/a\tb/}`");
}

#[test]
fn a_regex_body_has_classes_and_escapes() {
    kept("x = /[/]\t/");
    kept("x = /[[]\t/");
    kept("x = /[\\]/]\t/");
    kept("x = /\\/\t/");
    kept("x = /[\\\\]\t/");
    kept("x = /\\\\\t/");
    // The class that Devin found: a `/` in it did not end the literal.
    assert_eq!(
        minify("x = /[(/a/b]+/.exec(\t'q/\tz')"),
        "x = /[(/a/b]+/.exec( 'q/\tz')"
    );
}

#[test]
fn a_regex_of_any_length_is_found() {
    for length in [1_000, 1_024, 1_025, 5_000, 100_000] {
        let body = "a".repeat(length);
        kept(&format!("x = /{body}\tb/"));
        kept(&format!("x = /[/]{body}\tb/.test(y)"));
        assert_eq!(
            minify(&format!("x = /{body}\tb/ + y\t/ 2")),
            format!("x = /{body}\tb/ + y / 2")
        );
        // With no tab it is read as text, as before: its spaces are one.
        assert_eq!(
            minify(&format!("x = /{body}  b/")),
            format!("x = /{body} b/")
        );
    }
}

#[test]
fn a_regex_with_no_closing_slash_on_its_line_is_none_at_any_length() {
    let body = "a ".repeat(5_000);
    let source = format!("x = /{body}\tb\ny = 1");
    let words: Vec<&str> = source.split_whitespace().collect();
    assert_eq!(minify(&source), words.join(" "));
}

#[test]
fn deep_and_unbalanced_nesting_is_read() {
    kept(&format!("{}/a\tb/", "(".repeat(100_000)));
    kept(&format!("{}/a\tb/", "[{(".repeat(30_000)));
    kept(&format!(
        "{}\n/a\tb/",
        "{".repeat(50_000) + &"}".repeat(50_000)
    ));
    divides(&format!("{}\t/ 2", "f(x)".repeat(1_000)));
    // A closer with no opener takes nothing off the stack.
    divides(")))x / 2\t/ 3");
    kept(")))\n/a\tb/".replace(")))\n", "if (1) ").as_str());
}

/// A source costs a bounded amount per character, however a `/` and a bracket
/// are laid out. A scan from each `/` to the end of its line would take
/// seconds here, and a linear one takes milliseconds: the bound is generous, and
/// a loss of linearity fails the test and does not just hang it.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "a native test: only wasm32 traps on Instant::now"
)]
fn thousands_of_slashes_and_brackets_are_read_in_linear_time() {
    let units = [
        "/[", "/(", "(/", "=/\\", "{/", "/ ", "a/[ /", "/[/", "/\\/", "=/[\t/", "=/(\t", ";/\t[",
        "x=/a\t\\", "/]", "return/", "}/", ")/", "=/[/]", "=/a+//",
    ];
    for unit in units {
        let source = unit.repeat(15_000 / unit.len());
        for source in [source.clone(), format!("\t{source}\n{source}")] {
            let start = Instant::now();
            let _ = minify(&source);
            assert!(start.elapsed() < Duration::from_secs(1), "{unit:?}");
        }
    }
    // One long line that no regex closes, with a string at the end.
    let line = "=/[".repeat(10_000) + "\t'a/b//c'";
    assert!(minify(&line).ends_with("'a/b//c'"));
}

#[test]
fn a_regex_looked_for_in_vain_blocks_the_rest_of_its_line_and_not_the_next() {
    // The class is not closed, so no `/` after it on the line closes a literal.
    assert_eq!(minify("x = /[ /b\tc/"), "x = /[ /b c/");
    kept("x = /a\nb = /c\td/");
    kept("x = /(\n/c\td/");
    assert_eq!(minify("x = /(\u{2028}/c\td/"), "x = /( /c\td/");
    assert_eq!(minify("x = /(\r/c\td/"), "x = /( /c\td/");
}

#[test]
fn a_regex_after_one_with_no_tab_is_found() {
    kept("x = /a+/g; y = /b\tc/");
    kept("x = /a+/g, /b\tc/");
    kept("if (/a+/.test(s)) /b\tc/.test(s)");
}

#[test]
fn a_function_or_class_names_its_body_by_where_it_stands() {
    // After an operator it is an expression, so its `}` ends an operand...
    divides("x = {a: function () {} / 2\t/ 3}");
    divides("x = {a: class {} / 2\t/ 3}");
    divides("f(function () {} / 2\t/ 3)");
    divides("f(a, function () {} / 2\t/ 3)");
    divides("x = a || function () {} / 2\t/ 3");
    divides("x = () => function () {} / 2\t/ 3");
    divides("x = !function () {} / 2\t/ 3");
    divides(
        "x = async function () {} / 2\t/ 3"
            .replace("async ", "")
            .as_str(),
    );
    // ...and in a statement a declaration, so its `}` ends a statement.
    kept("x; function f() {}\n/a\tb/.test(y)");
    kept("{ function f() {}\n/a\tb/.test(y) }");
    kept("a: function f() {}\n/a\tb/.test(y)");
    kept("switch (x) { case 1: function f() {}\n/a\tb/.test(y) }");
    kept("if (x) function f() {}\n/a\tb/.test(y)");
    kept("else function f() {}\n/a\tb/.test(y)");
    // A member is no function.
    kept("o.function(a) {}\n/a\tb/.test(y)");
    kept("o.class(a) {}\n/a\tb/.test(y)");
    divides("x = o.function || {} / 2\t/ 3");
    divides("x = o.class || {} / 2\t/ 3");
    // A property called so is no body, to the end of the statement or the object.
    kept("x = function;\n{}\n/a\tb/.test(y)");
    kept("x = {function: 1}\nif (a) {}\n/a\tb/.test(y)");
}

#[test]
fn a_brace_after_a_colon_is_a_block_in_a_block_and_an_object_in_an_object() {
    divides("x = {a: {} / 2\t/ 3}");
    divides("x = {a: {b: {}} / 2\t/ 3}");
    kept("switch (x) { case 1: {}\n/a\tb/.test(y) }");
    kept("a: {}\n/a\tb/.test(y)");
    kept("{ a: {}\n/a\tb/.test(y) }");
}

#[test]
fn a_brace_opens_a_block_or_an_object_by_what_comes_before_it() {
    kept("x;{}\n/a\tb/.test(y)");
    kept("x = () => {}\n/a\tb/.test(y)");
    kept("else {}\n/a\tb/.test(y)");
    kept("if (x) {} {}\n/a\tb/.test(y)");
    kept("{ {}\n/a\tb/.test(y) }");
    kept("{ function f() {}\n/a\tb/.test(y) }");
    divides("x = {{}} / 2\t/ 3");
    divides("x = [{}, {}] / 2\t/ 3");
    divides("x = a ? {} : {} / 2\t/ 3".replace(": {}", ", {}").as_str());
    divides("f(x, {}) / 2\t/ 3");
    divides("x = {} / 2\t/ 3");
    divides("x = y\n{} / 2\t/ 3");
}

#[test]
fn a_tab_free_regex_is_read_as_it_always_was() {
    assert_eq!(minify("x = /a  b/"), "x = /a b/");
    assert_eq!(minify("if (x) /a  b/.test(y)"), "if (x) /a b/.test(y)");
    assert_eq!(minify("x = /'/; y = 1"), "x = /'/; y = 1");
    assert_eq!(minify("x = /[/*]/g; y /* c */ z"), "x = /[ z");
    // A closing slash that a comment touches: the comment, as before (here a
    // line comment, which takes the rest of the line).
    assert_eq!(minify("x = /a+//* c */ + 1"), "x = /a+");
    assert_eq!(minify("x = /a+//* c */ + 1\ny"), "x = /a+ y");
    assert_eq!(minify("x = /a+/\t// c\ny"), "x = /a+/ y");
    // What a comment touching it leaves is a `+` before a `/`: a regex may start after it.
    assert_eq!(minify("x = /a+/* c */\n/b\tc/"), "x = /a+ /b\tc/");
}
