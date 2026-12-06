//! What `main`'s `ImageResizer.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::Mutation;
use dioxus::prelude::*;
use logic_image_resize::{INITIAL_MODE, INITIAL_QUALITY, Mode};
use ui::shells::file_processor::BatchOutput;

use super::*;
use crate::convert::resize;

fn source(name: &str, mime_type: &str) -> Source {
    let bytes: Rc<[u8]> = Rc::from(&b"abc"[..]);
    Source::new(
        name.to_owned(),
        3,
        mime_type.to_owned(),
        bytes,
        (4, 2),
        None,
    )
}

fn controls(mode: Mode, format: &str) -> Controls {
    Controls {
        mode,
        width: Some(100.0),
        height: None,
        quality: INITIAL_QUALITY.to_owned(),
        format: format.to_owned(),
    }
}

/// Every text the controls draw.
fn texts(controls: Controls) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        controls,
    );
    let mut shown = Vec::new();
    for edit in dom.rebuild_to_vec().edits {
        if let Mutation::CreateTextNode { value, .. } = edit {
            shown.push(value);
        }
    }
    shown
}

/// What the Tool makes of a file, which waits for nothing on the host.
fn run(source: Source, controls: Controls) -> Result<BatchOutput, String> {
    let mut making = pin!(resize(Rc::new(source), controls));
    let mut waker = Context::from_waker(Waker::noop());
    match making.as_mut().poll(&mut waker) {
        Poll::Ready(made) => made,
        Poll::Pending => unreachable!("nothing waits for the browser"),
    }
}

fn says(shown: &[String], text: &str) -> bool {
    shown.iter().any(|each| each == text)
}

#[test]
fn a_fit_says_max_and_an_exact_size_says_width_and_height() {
    let fit = texts(controls(Mode::Fit, ORIGINAL));
    assert!(
        says(&fit, "Max width") && says(&fit, "Max height"),
        "{fit:?}"
    );
    for mode in [Mode::Cover, Mode::Stretch] {
        let exact = texts(controls(mode, ORIGINAL));
        assert!(says(&exact, "Width") && says(&exact, "Height"), "{exact:?}");
    }
}

#[test]
fn each_mode_says_what_it_does_under_the_controls() {
    for mode in [Mode::Fit, Mode::Cover, Mode::Stretch] {
        let shown = texts(controls(mode, ORIGINAL));
        assert!(says(&shown, mode.hint()), "{mode:?}: {shown:?}");
    }
}

#[test]
fn the_controls_start_at_fit_keep_original_and_90_percent() {
    assert_eq!(INITIAL_MODE, Mode::Fit);
    let shown = texts(controls(INITIAL_MODE, ORIGINAL));
    assert!(says(&shown, "Fit within"), "{shown:?}");
    assert!(says(&shown, "90% Qual."), "{shown:?}");
    assert!(
        says(
            &shown,
            "Quality applies to JPEG, WebP, and AVIF images; other formats are lossless."
        ),
        "{shown:?}"
    );
}

#[test]
fn a_lossless_format_says_it_has_no_quality() {
    let shown = texts(controls(Mode::Fit, "image/png"));
    assert!(
        says(
            &shown,
            "PNG is lossless, so it has no quality setting. Choose JPEG or WebP to set quality."
        ),
        "{shown:?}"
    );
    // The control is shown at 100% while it is not live, as on `main`.
    assert!(says(&shown, "100% Qual."), "{shown:?}");
    let lossy = texts(controls(Mode::Fit, "image/webp"));
    assert!(
        !lossy.iter().any(|text| text.contains("lossless")),
        "{lossy:?}"
    );
}

#[test]
fn a_result_is_named_with_the_extension_of_the_format() {
    let name = result_name(
        &source("My Photo.jpeg", "image/jpeg"),
        &controls(Mode::Fit, "image/webp"),
    );
    assert_eq!(name, "csr-dev-tools_My_Photo_0.webp");
}

#[test]
fn keeping_the_original_names_a_file_for_the_png_the_browser_falls_back_to() {
    // The browser has not been asked which formats it writes, so none is.
    let name = result_name(
        &source("a.b.jpeg", "image/jpeg"),
        &controls(Mode::Fit, ORIGINAL),
    );
    assert_eq!(name, "csr-dev-tools_a_b_0.png");
}

#[test]
fn the_zip_stores_each_result_under_its_name() {
    let entries: [(&str, &[u8]); 2] = [("wide.png", b"first"), ("tall.png", b"second")];
    let zip = zip_resized(&entries, 0).unwrap();
    assert!(zip.starts_with(b"PK\x03\x04"));
    let text = String::from_utf8_lossy(&zip);
    for (name, bytes) in entries {
        // A local header and an entry of the directory name it.
        assert_eq!(text.matches(name).count(), 2, "{name}");
        // Stored, not deflated.
        assert!(text.contains(&*String::from_utf8_lossy(bytes)), "{name}");
    }
}

#[test]
fn a_zip_of_a_name_that_cannot_be_an_entry_is_an_error_not_a_panic() {
    assert!(zip_resized(&[("../a.png", b"x")], 0).is_err());
}

/// A file the browser could not decode has no image: the run fails that file
/// with `main`'s message.
#[test]
fn a_file_with_no_decoded_image_fails_to_resize() {
    assert_eq!(
        run(
            source("a.png", "image/png"),
            controls(Mode::Fit, "image/webp")
        ),
        Err("Image loading failed: Failed to load image".to_owned())
    );
}

#[test]
fn a_format_the_control_does_not_offer_is_refused() {
    assert_eq!(
        run(
            source("a.png", "image/png"),
            controls(Mode::Fit, "image/tiff")
        ),
        Err("Invalid target format: image/tiff".to_owned())
    );
}
