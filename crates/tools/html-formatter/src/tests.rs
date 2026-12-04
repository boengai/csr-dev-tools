//! What `main`'s `HtmlFormatter.tsx`, `formatter.spec.ts` and the journeys do
//! with the source, through the Tool's own `compute`.

use ui::shells::transformer::Picks;

use super::*;

mod javascript;

/// What the Mode and Indent selects hold, as the shell saves them.
fn picks(mode: &str, indent: &str) -> String {
    Picks::encode(&[mode, indent])
}

/// The markup beautified with the Indent select at `indent`.
fn pretty(markup: &str, indent: &str) -> String {
    format(markup, &picks("beautify", indent))
}

/// The markup minified: the Indent select is not read.
fn minified(markup: &str) -> String {
    format(markup, &picks("minify", "2"))
}

/// `formatter.spec.ts` › formatHtml › should format minified HTML with 2-space indent.
#[test]
fn minified_html_is_formatted() {
    assert!(pretty("<div><p>hello</p></div>", "2").contains("  <p>"));
    assert_eq!(
        pretty("<div><p>hello</p></div>", "2"),
        "<div>\n  <p>\n    hello\n  </p>\n</div>"
    );
}

/// `formatter.spec.ts` › formatHtml › should format with 4-space indent.
#[test]
fn four_spaces_indent_four() {
    assert!(pretty("<div><p>hello</p></div>", "4").contains("    <p>"));
}

/// `formatter.spec.ts` › formatHtml › should format with tab indent.
#[test]
fn a_tab_indents_with_a_tab() {
    assert!(pretty("<div><p>hello</p></div>", "tab").contains("\t<p>"));
    assert_eq!(
        pretty("<a><b>c</b></a>", "tab"),
        "<a>\n\t<b>\n\t\tc\n\t</b>\n</a>"
    );
}

/// `formatter.spec.ts` › formatHtml and › minifyHtml › should return empty
/// string for empty input. The shell shows the empty state for a source that is
/// blank to JavaScript's `trim`; the logic answers `""` as `main` does.
#[test]
fn an_empty_source_is_an_empty_output() {
    for mode in ["beautify", "minify"] {
        assert_eq!(format("", &picks(mode, "2")), "");
        assert_eq!(format("   ", &picks(mode, "2")), "");
        assert_eq!(format(" \n\t", &picks(mode, "2")), "");
    }
}

/// `formatter.spec.ts` › minifyHtml › should remove whitespace between tags.
#[test]
fn whitespace_between_tags_is_removed() {
    assert_eq!(
        minified("<div>\n  <p>hello</p>\n</div>"),
        "<div><p>hello</p></div>"
    );
}

/// `formatter.spec.ts` › minifyHtml › should remove HTML comments.
#[test]
fn comments_are_removed() {
    assert_eq!(
        minified("<div><!-- comment --><p>hi</p></div>"),
        "<div><p>hi</p></div>"
    );
}

/// `formatter.spec.ts` › minifyHtml › should preserve whitespace inside `<pre>`,
/// `<script>`, `<style>` and `<code>` tags.
#[test]
fn kept_tags_keep_their_whitespace() {
    for block in [
        "<pre>\n    code here\n  </pre>",
        "<script>\n    const x = 1;\n  </script>",
        "<style>\n    .foo { color: red; }\n  </style>",
        "<code>  spaced  text  </code>",
        "<textarea>\n  typed  \n</textarea>",
    ] {
        assert!(minified(&format!("<div>\n  {block}\n</div>")).contains(block));
    }
}

/// `formatter.spec.ts` › minifyHtml › should handle self-closing tags.
#[test]
fn self_closing_tags_stay_self_closing() {
    let result = minified("<div>\n  <br />\n  <img src=\"test.png\" />\n</div>");
    assert!(result.contains("<br />"));
    assert!(result.contains("<img src=\"test.png\" />"));
}

/// `formatter.spec.ts` › minifyHtml › should handle nested attributes with quotes.
#[test]
fn attributes_with_quotes_are_kept() {
    assert_eq!(
        minified("<div class=\"foo bar\"  data-x=\"hello\">\n  <p>hi</p>\n</div>"),
        "<div class=\"foo bar\" data-x=\"hello\"><p>hi</p></div>"
    );
}

/// The journey that formats `codeFormattingData.html`
/// (`e2e/code-tools-extended.spec.ts` › HTML Formatter › formats HTML input),
/// and the one that minifies `<div>\n  <p>hello</p>\n</div>`: Beautify with two
/// spaces is what the Tool opens with.
#[test]
fn the_journeys_input_formats_and_the_default_is_beautify_with_two_spaces() {
    let opened = picks("beautify", "2");
    assert_eq!(
        format("<div><p>Hello World</p></div>", &opened),
        "<div>\n  <p>\n    Hello World\n  </p>\n</div>"
    );
    assert_eq!(
        minified("<div>\n  <p>hello</p>\n</div>"),
        "<div><p>hello</p></div>"
    );
}

/// Void elements, in any case, and a self-closing tag open no level.
#[test]
fn void_elements_open_no_level() {
    assert_eq!(
        pretty("<div><br><IMG src=a><hr/><span/></div>", "2"),
        "<div>\n  <br>\n  <IMG src=a>\n  <hr/>\n  <span/>\n</div>"
    );
}

/// The Mode select has two modes and the Indent select three; a mode or an
/// indent that is none of them is read as the first of each.
#[test]
fn an_unknown_choice_formats_with_two_spaces() {
    assert_eq!(
        format("<a><b></b></a>", &picks("zzz", "9")),
        "<a>\n  <b>\n  </b>\n</a>"
    );
    assert_eq!(format("<a><b></b></a>", ""), "<a>\n  <b>\n  </b>\n</a>");
}

/// A source nested far deeper than a line is indented stays bounded: `main`'s
/// formatter made 400 MB of a run of 20,000 `<pre>` (#654).
#[test]
fn a_deep_source_makes_bounded_output() {
    let source = "<a>".repeat(20_000);
    for indent in ["2", "4", "tab"] {
        assert!(
            pretty(&source, indent).len() < 140 * source.len(),
            "{indent}"
        );
    }
    assert_eq!(minified(&source), source);
}

/// Markup is text to the Tool, never a page: what it makes of a script, an
/// event handler or a frame is more text, and the code field shows it as text.
#[test]
fn markup_that_runs_is_only_text() {
    let attack =
        "<img src=x onerror=alert(1)><script>alert(2)</script><iframe src=\"javascript:alert(3)\">";
    for out in [pretty(attack, "2"), minified(attack)] {
        assert!(out.contains("onerror=alert(1)"));
        assert!(out.contains("alert(2)"));
        assert!(out.contains("javascript:alert(3)"));
    }
}

/// The entry runs `COMPUTE`: it beautifies or minifies as the Mode select says,
/// with the Indent select's width, and not always the one.
#[test]
fn the_entry_formats_as_the_selects_say() {
    assert_eq!(
        COMPUTE("<a><b>c</b></a>", &picks("beautify", "4")),
        Ok("<a>\n    <b>\n        c\n    </b>\n</a>".to_owned())
    );
    assert_eq!(
        COMPUTE("<a> <b>c</b> </a>", &picks("minify", "4")),
        Ok("<a><b>c</b></a>".to_owned())
    );
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(HtmlFormatterEntry(()).into_element().is_ok());
}
