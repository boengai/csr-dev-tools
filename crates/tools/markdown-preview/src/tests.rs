//! What the Tool makes of a source: the cases of `main`'s
//! `src/utils/markdown.spec.ts` with the whole output where that spec looks for
//! a part of it, the journey's source and the placeholder, and the bounds of
//! the renderer. `javascript.rs` compares the Tool with `main`, case by case.

use super::*;

mod javascript;

fn html(source: &str) -> String {
    rendered(source)
}

#[test]
fn the_journey_and_the_placeholder_render_as_main_renders_them() {
    // The word is split: Tailwind reads class names from every `.rs` file.
    assert_eq!(
        html(concat!("# Hello\n\nThis is **bold** and *ita", "lic*.")),
        concat!(
            "<h1>Hello</h1>\n<p>This is <strong>bold</strong> and <em>ita",
            "lic</em>.</p>\n"
        )
    );
    assert_eq!(
        html("# Hello World\n\nWrite **markdown** here..."),
        "<h1>Hello World</h1>\n<p>Write <strong>markdown</strong> here...</p>\n"
    );
}

/// The inputs of `markdown.spec.ts` and what each answers before the shell
/// sanitises it again: a script is gone, an event handler and a `javascript:`
/// address are neutered, and the rest is as written.
#[test]
fn the_cases_of_the_react_spec_render_as_before() {
    let cases = [
        ("# Hello", "<h1>Hello</h1>\n"),
        ("**bold**", "<p><strong>bold</strong></p>\n"),
        (
            "[link](https://example.com)",
            "<p><a href=\"https://example.com\">link</a></p>\n",
        ),
        ("<script>alert(\"xss\")</script>", ""),
        ("<div onload=\"alert(1)\">test</div>", "<div >test</div>\n"),
        ("<svg/onload=alert(1)>", ""),
        ("<img src=\"javascript:alert(1)\">", "<img src=\"#\">\n"),
        ("<form action=\"https://evil.com\"><input></form>", ""),
        ("<base href=\"https://evil.com\">", ""),
    ];
    for (source, expected) in cases {
        assert_eq!(html(source), expected, "source: {source:?}");
    }
}

/// Issue #328: a case-shifting character before a tag once hid the tag from
/// the sanitiser. `main` fixed it (#493) and the crate has the fix.
#[test]
fn a_tag_after_a_case_shifting_character_is_still_stripped() {
    for lead in ['\u{130}', '\u{1E9E}', '\u{23A}', '\u{212A}'] {
        let out = html(&format!("<div>{lead}<script>alert(1)</script></div>"));
        assert!(!out.contains("<script"), "{lead:?}: {out}");
        assert!(out.contains(lead), "{lead:?}: {out}");
    }
}

/// A Tool of a deep nesting, as `main` bounds it: 256 levels, then the rest is
/// text, and the call after still works.
#[test]
fn deep_nesting_is_bounded_as_on_main() {
    let quotes = html(&format!("{}x", "> ".repeat(300)));
    assert_eq!(quotes.matches("<blockquote>").count(), 256);
    assert_eq!(quotes.matches("</blockquote>").count(), 256);
    let items = html(&format!("{}x", "- ".repeat(300)));
    assert_eq!(
        items.matches("<ul>").count(),
        items.matches("</ul>").count()
    );
    assert!(items.matches("<ul>").count() <= 256);
    assert_eq!(html("**ok**"), "<p><strong>ok</strong></p>\n");
}

#[test]
fn a_huge_source_is_rendered_whole() {
    let text = "a ".repeat(50_000);
    let out = html(&text);
    assert!(out.starts_with("<p>a a a"), "{out:.20}");
    assert_eq!(out.matches('a').count(), 50_000);
}
