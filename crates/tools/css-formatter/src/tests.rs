//! What `main`'s `CssFormatter.tsx`, `formatter.spec.ts` and the journeys do
//! with the source, through the Tool's own `compute`.

use ui::shells::transformer::Picks;

use super::*;

mod javascript;

/// What the Mode and Indent selects hold.
fn chosen(mode: &str, indent: &str) -> String {
    Picks::encode(&[mode, indent])
}

fn beautify(source: &str, indent: &str) -> String {
    format(source, &chosen("beautify", indent))
}

fn minify(source: &str) -> String {
    format(source, &chosen("minify", "2"))
}

/// `formatter.spec.ts` › formatCss › should format minified CSS.
#[test]
fn minified_css_is_formatted() {
    assert!(beautify("body{color:red;margin:0}", "2").contains("  color: red;"));
    assert_eq!(
        beautify("body{color:red;margin:0}", "2"),
        "body {\n  color: red;\n  margin: 0\n}\n"
    );
}

/// `formatter.spec.ts` › formatCss › should format with 4-space indent.
#[test]
fn four_spaces_indent_four() {
    assert!(beautify("body{color:red}", "4").contains("    color: red"));
}

/// `TransformerShell.dom.spec.tsx` › the good fields: a saved tab indent.
#[test]
fn a_tab_indents_with_a_tab() {
    assert_eq!(beautify("a{b:c}", "tab"), "a {\n\tb: c\n}\n");
    assert!(beautify("a{b:c}", "tab").contains("a {\n\tb: c"));
}

/// `formatter.spec.ts` › formatCss › should return empty string for empty input
/// and › minifyCss › the same. The shell shows the empty state for a source
/// that is blank to JavaScript's `trim`; the logic answers `""` as `main` does.
#[test]
fn an_empty_source_is_an_empty_output() {
    for mode in ["beautify", "minify"] {
        assert_eq!(format("", &chosen(mode, "2")), "");
        assert_eq!(format(" \n\t", &chosen(mode, "2")), "");
    }
}

/// `formatter.spec.ts` › formatCss › should not put a space in pseudo-selectors.
#[test]
fn a_pseudo_selector_has_no_space() {
    assert_eq!(beautify("a:hover{b:c}", "2"), "a:hover {\n  b: c\n}\n");
    assert_eq!(beautify("a::before{b:c}", "2"), "a::before {\n  b: c\n}\n");
}

/// `formatter.spec.ts` › formatCss › should not read an unquoted url as a comment.
#[test]
fn an_unquoted_url_is_not_a_comment() {
    assert_eq!(
        beautify("a{background:url(x/*y)}b:hover{c:d}", "2"),
        "a {\n  background: url(x/*y)\n}\nb:hover {\n  c: d\n}\n"
    );
}

/// `formatter.spec.ts` › formatCss @supports › should keep pseudo-class
/// colons inside `selector()`.
#[test]
fn a_selector_test_keeps_its_pseudo_class_colons() {
    assert_eq!(
        beautify("@supports selector(a:hover){b{c:d}}", "2"),
        "@supports selector(a:hover) {\n  b {\n    c: d\n  }\n}\n"
    );
}

/// `formatter.spec.ts` › minifyCss › should minify CSS, and the journey that
/// minifies `body {\n  color: red;\n  margin: 0;\n}`.
#[test]
fn css_is_minified() {
    assert_eq!(
        minify("body {\n  color: red;\n  margin: 0;\n}"),
        "body{color:red;margin:0}"
    );
}

/// `formatter.spec.ts` › minifyCss › should remove comments.
#[test]
fn comments_are_removed() {
    let result = minify("/* comment */body { color: red; }");
    assert!(!result.contains("comment"));
    assert_eq!(result, "body{color:red}");
}

/// `formatter.spec.ts` › minifyCss › should preserve content inside CSS string
/// literals, quoted URLs with special characters, and a string that holds `;}`.
#[test]
fn strings_are_kept_whole() {
    assert!(minify(".foo { content: \"hello { world }\"; }").contains("\"hello { world }\""));
    assert!(
        minify(".bar { background: url(\"data:image/svg+xml;base64,abc\"); }")
            .contains("\"data:image/svg+xml;base64,abc\"")
    );
    assert_eq!(minify("a{content:\";}\"}"), "a{content:\";}\"}");
}

/// The journey that formats `codeFormattingData.css`
/// (`e2e/code-tools-extended.spec.ts` › CSS Formatter › formats CSS input).
#[test]
fn the_journeys_input_formats_and_the_default_is_beautify_with_two_spaces() {
    let opened = chosen("beautify", "2");
    assert_eq!(
        format("body{color:red;margin:0}", &opened),
        "body {\n  color: red;\n  margin: 0\n}\n"
    );
}

/// The Mode select has two modes and the Indent select three, as `main`'s
/// `FieldForm`s do; a mode or an indent that is none of them is read as the
/// first of each.
#[test]
fn an_unknown_choice_formats_with_two_spaces() {
    assert_eq!(format("a{b:c}", &chosen("zzz", "9")), "a {\n  b: c\n}\n");
    assert_eq!(format("a{b:c}", ""), "a {\n  b: c\n}\n");
}

/// A source nested far deeper than a line is indented stays bounded: `main`'s
/// formatter made 256 MB of a run of 16,000 `a{` (#654).
#[test]
fn a_deep_source_makes_bounded_output() {
    let source = "a{".repeat(20_000);
    for indent in ["2", "4", "tab"] {
        assert!(
            beautify(&source, indent).len() < 140 * source.len(),
            "{indent}"
        );
    }
    assert_eq!(minify(&source), source);
}

/// The entry runs `COMPUTE`: it beautifies or minifies as the Mode select says,
/// with the Indent select's width, and not always the one.
#[test]
fn the_entry_formats_as_the_selects_say() {
    assert_eq!(
        COMPUTE("a{b:c}", &chosen("beautify", "4")),
        Ok("a {\n    b: c\n}\n".to_owned())
    );
    assert_eq!(
        COMPUTE("a { b: c }", &chosen("minify", "4")),
        Ok("a{b:c}".to_owned())
    );
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(CssFormatterEntry(()).into_element().is_ok());
}
