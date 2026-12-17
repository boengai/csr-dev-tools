//! What `main`'s `JavaScriptMinifier.tsx`, `formatter.spec.ts` and the journeys
//! do with the source, through the Tool's own `compute`.

use ui::shells::transformer::{Opens, Picks};

use super::*;

mod differences;
mod javascript;

/// What the Mode and Indent selects hold, and what `compute` makes of them.
fn run(source: &str, mode: &str, indent: &str) -> String {
    format(source, &chosen(mode, indent))
}

fn chosen(mode: &str, indent: &str) -> String {
    Picks::encode(&[mode, indent])
}

fn beautify(source: &str, indent: &str) -> String {
    run(source, "beautify", indent)
}

fn minify(source: &str) -> String {
    run(source, "minify", "2")
}

/// `formatter.spec.ts` › formatJs › should format minified JS.
#[test]
fn minified_js_is_formatted() {
    assert!(beautify("function foo(){return 1}", "2").contains("  return 1"));
    assert_eq!(
        beautify("function foo(){return 1}", "2"),
        "function foo() {\n  return 1\n}"
    );
}

/// The Indent select's 4 spaces and Tab.
#[test]
fn four_spaces_indent_four_and_a_tab_indents_with_a_tab() {
    assert_eq!(beautify("a{b}", "4"), "a {\n    b\n}");
    assert_eq!(beautify("a{b}", "tab"), "a {\n\tb\n}");
}

/// `formatter.spec.ts` › formatJs › should return empty string for empty input
/// and › minifyJs › the same. The shell shows the empty state for a source that
/// is blank to JavaScript's `trim`; the logic answers `""` as `main` does.
#[test]
fn an_empty_source_is_an_empty_output() {
    for mode in ["beautify", "minify"] {
        assert_eq!(format("", &chosen(mode, "2")), "");
        assert_eq!(format(" \n\t", &chosen(mode, "2")), "");
    }
}

/// `formatter.spec.ts` › formatJs › should keep a line comment from swallowing
/// the next line.
#[test]
fn a_line_comment_does_not_swallow_the_next_line() {
    assert_eq!(beautify("x=1// c\ny=2", "2"), "x=1// c\ny=2");
}

/// `formatter.spec.ts` › minifyJs › should remove line comments and block comments.
#[test]
fn comments_are_removed() {
    let result = minify("var a = 1; // comment\nvar b = 2;");
    assert!(!result.contains("comment"));
    assert!(!minify("/* block */var a = 1;").contains("block"));
}

/// `formatter.spec.ts` › minifyJs › should preserve URLs inside string literals,
/// comment-like content inside strings, and the spaces inside a string.
#[test]
fn strings_are_kept_whole() {
    assert!(minify("var url = \"http://example.com\";").contains("\"http://example.com\""));
    assert!(minify("var s = '/* not a comment */';").contains("'/* not a comment */'"));
    assert_eq!(minify("x = \"a    b\""), "x = \"a    b\"");
}

/// `formatter.spec.ts` › minifyJs › should replace newlines with spaces to
/// preserve statement separation.
#[test]
fn a_newline_is_a_space() {
    assert!(minify("var a = 1;\nvar b = 2;").contains("var a = 1; var b = 2;"));
}

/// `formatter.spec.ts` › minifyJs › should not end a template hole at a brace
/// inside a comment, and should read a template literal as a string.
#[test]
fn a_template_literal_is_a_string() {
    let source = "u = `${ /* } */ `a  b` }`; v()";
    assert_eq!(minify(source), source);
    assert_eq!(minify("u = `http://host`; v()"), "u = `http://host`; v()");
}

/// The journeys that minify and beautify (`e2e/code-tools-extended.spec.ts` ›
/// JavaScript Minifier), and the default: Minify.
#[test]
fn the_journeys_inputs_are_processed() {
    assert_eq!(
        minify("function hello(  ) {  return   \"world\" ;  }"),
        "function hello( ) { return \"world\" ; }"
    );
    assert_eq!(
        beautify("function hello(){return\"world\"}", "2"),
        "function hello() {\n  return\"world\"\n}"
    );
}

/// The Mode select has two modes and the Indent select three, as `main`'s
/// `FieldForm`s do; a mode that is neither is read as Beautify, as the shell
/// reads it, and an indent that is none of them as two spaces.
#[test]
fn an_unknown_choice_beautifies_with_two_spaces() {
    assert_eq!(format("a{b}", &chosen("zzz", "9")), "a {\n  b\n}");
    assert_eq!(format("a{b}", ""), "a {\n  b\n}");
}

/// A source nested far deeper than a line is indented stays bounded (#654): the
/// output is a bounded multiple of the source, under each indent.
#[test]
fn a_deep_source_makes_bounded_output() {
    let source = "a{".repeat(20_000);
    let bound = 140 * source.len();
    assert!(
        ["2", "4", "tab"]
            .iter()
            .all(|indent| beautify(&source, indent).len() < bound)
    );
    assert_eq!(minify(&source), source);
}

/// The entry runs `COMPUTE`: it minifies or beautifies as the Mode select says,
/// with the Indent select's width, and not always the one.
#[test]
fn the_entry_processes_as_the_selects_say() {
    assert_eq!(
        COMPUTE("a{b}", &chosen("beautify", "4")),
        Ok("a {\n    b\n}".to_owned())
    );
    assert_eq!(
        COMPUTE("a  {  b  }", &chosen("minify", "4")),
        Ok("a { b }".to_owned())
    );
}

/// The entry's props carry the note beside the selects, which is the size
/// note, and the `compute` that runs as the selects say: a note left out, or a
/// `compute` that always minified, would pass the journeys, which only check
/// that output appears.
#[test]
fn the_entry_shows_the_size_note_beside_the_selects() {
    let props = props();
    let note = props.note.unwrap();
    assert_eq!(note("a  b", "a b"), "4 B → 3 B (25.0% savings)");
    assert_eq!(
        (props.compute)("a{b}", &chosen("beautify", "2")),
        Ok("a {\n  b\n}".to_owned())
    );
    assert_eq!(props.trigger_label, "Minify / Beautify");
}

/// `main`'s Tool opens in Minify, listing it first, with Indent after it. The
/// journeys cannot tell: the minify journey only checks that output appears, and
/// the persistence journey starts from a saved mode.
#[test]
fn the_tool_opens_in_minify() {
    let selects = <Opening as Opens>::SELECTS;
    assert_eq!(selects[0].label, "Mode");
    assert_eq!(selects[0].initial, "minify");
    assert_eq!(selects[0].options[0].value, "minify");
    assert_eq!(selects[1].label, "Indent");
    assert_eq!(selects[1].only_while, Some((0, "beautify")));
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(JavascriptMinifierEntry(()).into_element().is_ok());
}
