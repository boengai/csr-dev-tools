//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `markdown` wasm package, asked what `MarkdownPreview.tsx` asks
//! (`renderMarkdown`). The corpus holds the Markdown of every example in the
//! `CommonMark` and GFM specs, cases for each kind of block and inline (tables,
//! task lists, strikethrough, autolinks, fences), links and images with
//! `javascript:` and `data:` addresses, raw HTML with scripts, handlers and
//! styles in every context, Unicode that shifts case, malformed text, inputs of
//! a few hundred levels and tens of thousands of characters, and mixtures of
//! every piece. The answer is the HTML before the shell sanitises it.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
struct Case {
    input: String,
    /// `main` does not render a blank source: the shell shows the empty state.
    #[serde(default)]
    blank: bool,
    /// What `main` answered.
    html: Option<String>,
}

fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 4000, "the corpus lost its cases");
    cases
}

#[test]
fn every_source_renders_as_main_renders_it() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        assert_eq!(
            html(&case.input),
            case.html.unwrap(),
            "source: {:?}",
            case.input
        );
    }
}

/// The shell's blank is `main`'s `trim()`, so a source `main` did not render is
/// one the shell does not give to the Tool.
#[test]
fn a_source_main_does_not_render_is_blank_to_the_shell() {
    let blank: Vec<_> = corpus().into_iter().filter(|case| case.blank).collect();
    assert!(blank.len() > 10, "the corpus lost its blank sources");
    for case in blank {
        assert!(trim_js(&case.input).is_empty(), "{:?}", case.input);
    }
}

/// The other way: the Tool renders a source `main` renders, so nothing `main`
/// shows is blank to the shell.
#[test]
fn a_source_main_renders_is_not_blank_to_the_shell() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        assert!(!trim_js(&case.input).is_empty(), "{:?}", case.input);
    }
}
