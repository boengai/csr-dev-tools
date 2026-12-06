//! The layout: what the compile's error hides, and the one notice of the files
//! that were skipped.

use dioxus::prelude::*;

use super::super::{PdfBytes, SortablePdfLayout};
use super::words;

fn has(words: &[String], expected: &str) -> bool {
    words.iter().any(|word| word == expected)
}

fn layout(
    error: Option<&str>,
    bytes: PdfBytes,
    skipped: &[&str],
    compile_skipped: &[&str],
) -> Element {
    rsx! {
        SortablePdfLayout {
            accept: "application/pdf",
            bytes,
            compile_skipped: compile_skipped.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>(),
            controls: rsx! {
                p { "1 image per page" }
            },
            error: error.map(str::to_owned),
            filename_slug: "combined",
            on_files: |_| {},
            skipped: skipped.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>(),
            upload_label: "Select PDF files",
            upload_name: "combine-pdf-source",
            p { "the cards" }
        }
    }
}

#[test]
fn a_compiled_file_has_a_download_and_a_preview() {
    fn app() -> Element {
        layout(None, PdfBytes::new(vec![1]), &[], &[])
    }
    let words = words(app);
    assert!(has(&words, "Download"), "{words:?}");
    assert!(has(&words, "PDF preview"), "{words:?}");
    assert!(has(&words, "1 image per page"), "{words:?}");
    assert!(
        has(&words, "the cards") && has(&words, "Select PDF files"),
        "{words:?}"
    );
}

#[test]
fn with_nothing_compiled_there_is_no_download_and_no_preview_but_the_controls_stay() {
    fn app() -> Element {
        layout(None, PdfBytes::default(), &[], &[])
    }
    let words = words(app);
    assert!(
        !has(&words, "Download") && !has(&words, "PDF preview"),
        "{words:?}"
    );
    assert!(has(&words, "1 image per page"), "{words:?}");
}

#[test]
fn an_error_says_so_and_hides_the_download_the_preview_and_the_controls() {
    fn app() -> Element {
        layout(
            Some("Failed to generate PDF"),
            PdfBytes::new(vec![1]),
            &[],
            &[],
        )
    }
    let words = words(app);
    assert!(has(&words, "Failed to generate PDF"), "{words:?}");
    for hidden in ["Download", "PDF preview", "1 image per page"] {
        assert!(!has(&words, hidden), "{hidden} in {words:?}");
    }
    assert!(has(&words, "the cards"), "the cards stay: {words:?}");
}

#[test]
fn the_files_the_upload_and_the_compile_skipped_are_one_notice() {
    fn app() -> Element {
        layout(None, PdfBytes::new(vec![1]), &["a.txt"], &["locked.pdf"])
    }
    let words = words(app);
    assert!(
        has(&words, "Skipped 2 unsupported files: a.txt, locked.pdf"),
        "{words:?}"
    );
}

#[test]
fn an_error_takes_the_stale_compile_skips_with_its_bytes_but_not_the_uploads() {
    fn app() -> Element {
        layout(
            Some("boom"),
            PdfBytes::new(vec![1]),
            &["a.txt"],
            &["locked.pdf"],
        )
    }
    let words = words(app);
    // The slot says the error and no notice beside it.
    assert!(has(&words, "boom"), "{words:?}");
    assert!(
        !words.iter().any(|word| word.starts_with("Skipped")),
        "{words:?}"
    );
}
