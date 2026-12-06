//! Cases that Devin found on #792, one reading each of the tokenizer: nested
//! function bodies, a line break inside a string, a comment or a template, an
//! `async` function, a conditional's colon, the delimiter of a `for` head, and a
//! field named `function` or `class`. A tab is the probe: the tab inside a regex
//! is kept, one around a division is a space.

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
fn a_function_in_a_parameter_default_leaves_the_outer_body_its_kind() {
    divides("x = function (a = function () {}) {} / 2\t/ 3");
    divides("x = function (a = class {}, b = function () {}) {} / 2\t/ 3");
    divides("x = function (a = () => function () {}) {} / 2\t/ 3");
    kept("function f(a = function () {}) {}\n/a\tb/.test(y)");
    kept("class A extends f(function () {}) {}\n/a\tb/.test(y)");
    // Devin: the tab before the comment let a regex take its first slash.
    assert_eq!(
        minify("n = function (a = function () {}) {} / y\t// note\n; ran = true;"),
        "n = function (a = function () {}) {} / y ; ran = true;"
    );
}

#[test]
fn a_line_break_in_a_comment_a_string_or_a_template_ends_a_search_in_vain() {
    assert_eq!(minify("x = /( /* \n */ /c\td/"), "x = /( /c\td/");
    // A string and a template are copied as written, line break included.
    let template = "x = /[ `a\nb`, /c\td/";
    assert_eq!(minify(template), template);
    let continued = "x = /[ 'a\\\nb', /c\td/";
    assert_eq!(minify(continued), continued);
    assert_eq!(minify("x = /[ /b\tc/"), "x = /[ /b c/");
}

#[test]
fn an_async_function_is_judged_by_what_stands_before_the_async() {
    divides("x = async function () {} / 2\t/ 3");
    divides("f(async function () {} / 2\t/ 3)");
    divides("x = {a: async function () {} / 2\t/ 3}");
    kept("async function f() {}\n/a\tb/.test(y)");
    kept("x; async function f() {}\n/a\tb/.test(y)");
    // A member or a name that is not `async` leaves the judging to what is before the `function`.
    kept("x = o.async function f() {}\n/a\tb/.test(y)");
    kept("x = w function f() {}\n/a\tb/.test(y)");
    // As a name it divides.
    divides("async / 2\t/ 3");
    divides("x = async / 2\t/ 3");
}

#[test]
fn the_colon_of_a_conditional_is_an_operator() {
    divides("x = a ? {} : {} / 2\t/ 3");
    divides("x = a ? {b: 1} : {} / 2\t/ 3");
    divides("x = a ? b : function () {} / 2\t/ 3");
    divides("x = a ? function () {} : class {} / 2\t/ 3");
    divides("x = a ? [b ? 1 : 2] : {} / 2\t/ 3");
    divides("x = a ? (b ? 1 : 2) : {} / 2\t/ 3");
    divides("x = a ? b ? 1 : 2 : {} / 2\t/ 3");
    divides("x = a ? {b: {c: 1}} : {} / 2\t/ 3");
    // Any other colon is a label's, a `case`'s or a property's, and a `?.` and
    // a `??` open no conditional.
    kept("switch (x) { case a ? 1 : 2: {}\n/a\tb/.test(y) }");
    kept("x = a?.b; switch (x) { case 1: {}\n/a\tb/.test(y) }");
    kept("x = a ?? b; l: {}\n/a\tb/.test(y)");
    kept("x = a?.b; l: {}\n/a\tb/.test(y)");
    kept("x = a?.[0]; l: {}\n/a\tb/.test(y)");
    // `?.` followed by a digit is a conditional with a number (`a?.5:1`).
    divides("x = a?.5:{} / 2\t/ 3");
    kept("l: {}\n/a\tb/.test(y)");
}

#[test]
fn a_binding_called_of_is_a_name_and_the_delimiter_after_it_is_the_keyword() {
    kept("for (const of of /a\tb/.exec(s)) use(x)");
    kept("for (let of of /a\tb/.exec(s)) use(x)");
    kept("for (var of of /a\tb/.exec(s)) use(x)");
    kept("for ((x) of /a\tb/.exec(s)) use(x)");
    kept("for ([a, b] of /a\tb/.exec(s)) use(x)");
    divides("for (const of = of / 2\t/ 3;;) use(x)");
}

#[test]
fn a_field_called_function_or_class_opens_no_body() {
    divides("class A { function = {} / 2\t/ 3 }");
    divides("class A { class = {} / 2\t/ 3 }");
    divides("class A { static function = {} / 2\t/ 3 }");
    divides("class A { function = function () {} / 2\t/ 3 }");
    kept("class A { function = 1; m() {}\n}\n/a\tb/.test(y)");
}

#[test]
fn let_is_a_name_before_a_slash_and_a_keyword_before_a_binding() {
    // Devin, round 2: a tab and a comment after `let /` read the comment's slash as a regex's.
    assert_eq!(
        minify("var let = 10; let / 2\t// note\n; run();"),
        "var let = 10; let / 2 ; run();"
    );
    divides("x = let / 2\t/ 3");
    kept("for (let of of /a\tb/.exec(s)) use(x)");
    kept("for (var of of /a\tb/.exec(s)) use(x)");
    kept("for (const of of /a\tb/.exec(s)) use(x)");
    kept("for (const x of /a\tb/.exec(s)) use(x)");
    divides("for (let of = of / 2\t/ 3;;) use(x)");
}

#[test]
fn a_number_takes_one_dot_and_the_next_is_a_member() {
    assert_eq!(
        minify("x = 1..if(0) / \"\t///\".length"),
        "x = 1..if(0) / \"\t///\".length"
    );
    divides("x = 1.5.if(0) / 2\t/ 3");
    divides("x = 1..for(0) / 2\t/ 3");
    divides("x = 1.5.toFixed() / 2\t/ 3");
    divides("x = 1. / 2\t/ 3");
    divides("x = 1.e3 / 2\t/ 3");
}

#[test]
fn a_class_body_is_found_after_a_heritage_that_holds_brackets() {
    let divided = "x = class extends bases[{}]() {} / \"\t///\".length";
    assert_eq!(minify(divided), divided);
    divides("x = class extends (class {}) {} / 2\t/ 3");
    divides("x = class extends f({}) {} / 2\t/ 3");
    divides(
        "x = class extends {}.x {} / 2\t/ 3"
            .replace("{}.x", "o[{}]")
            .as_str(),
    );
    kept("class A extends B[{}]() {}\n/a\tb/.test(y)");
    kept("class A extends (class {}) {}\n/a\tb/.test(y)");
    kept("function f(a = [{}], b = {}) {}\n/a\tb/.test(y)");
}

/// A property called `class` queues a body each: the work of dropping them is
/// that of the ones dropped, not of all that are queued at each assignment.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "a native test: only wasm32 traps on Instant::now"
)]
fn many_property_names_called_class_are_dropped_in_linear_time() {
    let source = format!(
        "x = {{{}other: ({}0)}}",
        "class:0,".repeat(30_000),
        "a=0,".repeat(30_000)
    );
    let start = Instant::now();
    let _ = minify(&source);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn a_property_called_class_or_function_is_dropped_at_its_colon() {
    // Devin, round 3: the key's body outlived `[{}]` and was taken by a method.
    assert_eq!(
        minify("const o = { class: [{}], m() { {} /a\tb//* note */.test(s); } };"),
        "const o = { class: [{}], m() { {} /a\tb/ .test(s); } };"
    );
    assert_eq!(
        minify("o = { function: [{}], m() { {} /a\tb/.test(s) } }"),
        "o = { function: [{}], m() { {} /a\tb/.test(s) } }"
    );
    divides("o = { class: {}, a: {} / 2\t/ 3 }");
    // A conditional's colon is no property's.
    divides("x = a ? class {} : function () {} / 2\t/ 3");
}

#[test]
fn an_expression_in_a_for_head_after_a_semicolon_is_no_statement() {
    // Devin, round 4: the `;` of a head made the next `{}` a block, so the `/`
    // after it started a regex and took the first slash of the comment.
    assert_eq!(
        minify("for (;; i = {} / 2\t// note\n) {}"),
        "for (;; i = {} / 2 ) {}"
    );
    divides("for (i = 0; i < n; f = function () {} / 2\t/ 3) {}");
    divides("for (; x = class {} / 2\t/ 3;) {}");
    // A `;` inside a body in the head ends a statement; a regex follows its block.
    kept("for (f = function () { a; {} /a\tb/.test(s); }; ;) {}");
    // The body of a loop is a statement: a regex after its block.
    kept("for (;;) {}\n/a\tb/.test(y)");
    // The head is closed: the `;` of a block at its depth ends a statement.
    kept("for (;;) { a; {} /a\tb/.test(s) }");
    kept("if (a) { for (;;) {} b; {} /a\tb/.test(s) }");
}

#[test]
fn of_in_a_body_inside_a_for_head_is_a_name() {
    // Devin, round 5: the head's `of` was read inside a function in the head, so
    // the `/` after a name was a regex, and the string after it lost its tail.
    divides("for (f = function () { {} of / 2\t'a///' }; ;) {}");
    divides("for (f of function () { x of / 2\t'a///' }) {}");
    // The head's own `of` still starts an expression.
    kept("for (x of /a\tb/.exec(s)) {}");
}

#[test]
fn a_stray_square_bracket_leaves_the_head_its_of() {
    // Devin, round 6: a misread regex left a `[` open, which moved `of` off the
    // head's depth, so the regex of the iterable lost its tab.
    assert_eq!(
        minify("for (x = /[/* n */\n x of /a\tb/.exec(s)) {}"),
        "for (x = /[ x of /a\tb/.exec(s)) {}"
    );
    assert_eq!(
        minify("for (x = /[/* n */\n y; x of /a\tb/.exec(s);) {}"),
        "for (x = /[ y; x of /a\tb/.exec(s);) {}"
    );
}
