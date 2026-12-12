//! What the body draws for each state.

use dioxus::prelude::*;

use super::super::view::Screen;
use crate::kits::sortable_pdf::PdfBytes;
use crate::test_support::templates::{Templates, templates};

/// What a render holds: its text and its `aria-label`s.
fn words(app: fn() -> Element) -> Vec<String> {
    let found: Templates = templates(app);
    let labels = found
        .attributes
        .iter()
        .filter(|(name, _)| *name == "aria-label")
        .map(|(_, value)| (*value).to_owned());
    found
        .texts
        .iter()
        .map(|text| (*text).to_owned())
        .chain(labels)
        .chain(found.written)
        .collect()
}

fn has(words: &[String], expected: &str) -> bool {
    words.iter().any(|word| word == expected)
}

fn screen(
    fault: Option<&str>,
    error: Option<&str>,
    undrawn: Option<&str>,
    pending: bool,
) -> Element {
    rsx! {
        Screen {
            label: "HTML Input",
            name: "html-to-pdf-source",
            placeholder: "<h1>Title</h1>",
            filename_slug: "html",
            source: "<p>x</p>",
            fault: fault.map(str::to_owned),
            error: error.map(str::to_owned),
            undrawn: undrawn.map(str::to_owned),
            pages: std::rc::Rc::from([]),
            pdf: PdfBytes::new(vec![1]),
            pending,
            on_input: move |_| {},
            on_fault: move |_| {},
        }
    }
}

#[test]
fn with_nothing_compiled_there_is_the_empty_preview_and_a_download() {
    fn app() -> Element {
        screen(None, None, None, false)
    }
    let words = words(app);
    for expected in [
        "HTML Input",
        "Preview",
        "Download",
        "Empty preview",
        "Start typing to see a preview.",
    ] {
        assert!(has(&words, expected), "{expected}: {words:?}");
    }
    assert!(!has(&words, "Compiling…"), "{words:?}");
}

#[test]
fn a_source_awaiting_its_compile_says_so() {
    fn app() -> Element {
        screen(None, None, None, true)
    }
    assert!(has(&words(app), "Compiling…"));
}

#[test]
fn a_compiles_error_hides_the_download_and_the_preview() {
    fn app() -> Element {
        screen(None, Some("Typst compile failed: x"), None, false)
    }
    let words = words(app);
    assert!(has(&words, "Typst compile failed: x"), "{words:?}");
    assert!(
        !has(&words, "Download") && !has(&words, "Empty preview"),
        "{words:?}"
    );
}

#[test]
fn the_editors_fault_is_said_and_hides_nothing() {
    fn app() -> Element {
        screen(Some("the editor did not load"), None, None, false)
    }
    let words = words(app);
    assert!(has(&words, "the editor did not load"), "{words:?}");
    assert!(has(&words, "Download"), "{words:?}");
}

/// #923: a page that could not be sanitised says why and hides the preview, and
/// the PDF, which the worker made, is still there to download.
#[test]
fn a_page_that_could_not_be_drawn_hides_the_preview_and_not_the_download() {
    fn app() -> Element {
        screen(None, None, Some("the sanitiser did not load"), false)
    }
    let words = words(app);
    assert!(has(&words, "the sanitiser did not load"), "{words:?}");
    assert!(has(&words, "Download"), "{words:?}");
    assert!(!has(&words, "Empty preview"), "{words:?}");
}

/// #1069: the PDF is of the source before the edit until its compile lands, so
/// a press in that window would save the wrong file. The button stays, and
/// stays focusable: `aria-disabled`, not `disabled`.
#[test]
fn a_source_awaiting_its_compile_keeps_the_download_unavailable_and_focusable() {
    fn app() -> Element {
        screen(None, None, None, true)
    }
    fn settled() -> Element {
        screen(None, None, None, false)
    }
    let pending = templates(app);
    assert!(pending.texts.contains(&"Download"), "{:?}", pending.texts);
    assert!(
        pending.set.contains(&("aria-disabled", "true".to_owned())),
        "{:?}",
        pending.set
    );
    assert!(
        pending.set.contains(&("disabled", "false".to_owned())),
        "not `disabled`, which would take focus off it: {:?}",
        pending.set
    );
    let settled = templates(settled);
    assert!(
        !settled.set.contains(&("aria-disabled", "true".to_owned())),
        "{:?}",
        settled.set
    );
}
