//! What `main`'s `ImageConvertor.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::Mutation;
use dioxus::prelude::*;
use logic_image_convert::{FORMATS, INITIAL_FORMAT, INITIAL_QUALITY};
use ui::shells::file_processor::BatchOutput;

use super::*;
use crate::convert::{as_it_is, convert, encoder_for};

fn source(name: &str, mime_type: &str) -> Source {
    Source::new(
        name.to_owned(),
        3,
        mime_type.to_owned(),
        Rc::from(&b"abc"[..]),
        (4, 2),
        None,
    )
}

fn controls(format: &str) -> Controls {
    Controls {
        format: format.to_owned(),
        quality: INITIAL_QUALITY.to_owned(),
    }
}

fn texts(controls: Controls) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        controls,
    );
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

fn run(source: Source, controls: Controls) -> Result<BatchOutput, String> {
    let mut run = pin!(convert(Rc::new(source), controls));
    let Poll::Ready(made) = run.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        unreachable!("nothing waits for the browser")
    };
    made
}

#[test]
fn the_controls_start_at_webp_and_80_percent() {
    let shown = texts(controls(INITIAL_FORMAT));
    assert!(shown.contains(&"80% Qual.".to_owned()), "{shown:?}");
}

#[test]
fn every_format_the_control_offers_is_one_the_browser_is_asked_for() {
    for format in FORMATS {
        let kind = encoder_for(format.mime_type);
        assert_eq!(
            kind.map(platform::image::Format::mime_type),
            Some(format.mime_type)
        );
    }
    assert_eq!(encoder_for("image/tiff"), None);
}

#[test]
fn a_result_is_named_with_the_extension_of_the_format() {
    let name = result_name(
        &source("My Photo.jpeg", "image/jpeg"),
        &controls("image/jpeg"),
    );
    assert_eq!(name, "csr-dev-tools_My_Photo_0.jpg");
    let name = result_name(&source("a.b.png", "image/png"), &controls("image/webp"));
    assert_eq!(name, "csr-dev-tools_a_b_0.webp");
}

#[test]
fn the_zip_holds_each_result_under_its_name() {
    let zip = zip_converted(&[("a.png", b"one"), ("b.png", b"two")], 1_800_000_000_000).unwrap();
    assert_eq!(&zip[..4], b"PK\x03\x04");
    let text = String::from_utf8_lossy(&zip);
    assert!(text.contains("a.png") && text.contains("b.png"));
    assert!(
        text.contains("one") && text.contains("two"),
        "stored, not deflated"
    );
}

#[test]
fn a_zip_of_a_name_that_cannot_be_an_entry_is_an_error_not_a_panic() {
    assert!(zip_converted(&[("../a.png", b"x")], 0).is_err());
}

/// A file the browser could not decode has no image: the run fails that file
/// with `main`'s message.
#[test]
fn a_file_with_no_decoded_image_fails_to_convert() {
    assert_eq!(
        run(source("a.png", "image/png"), controls("image/webp")),
        Err("Image loading failed: Failed to load image".to_owned())
    );
}

#[test]
fn a_format_the_control_does_not_offer_is_refused() {
    assert_eq!(
        run(source("a.png", "image/png"), controls("image/tiff")),
        Err("Invalid target format: image/tiff".to_owned())
    );
}

#[test]
fn a_file_already_in_a_lossless_target_is_handed_back_unchanged() {
    let made = as_it_is(&source("a.png", "image/png"), (4, 2));
    assert_eq!(
        made,
        BatchOutput {
            mime_type: "image/png".to_owned(),
            bytes: b"abc".to_vec(),
            width: 4,
            height: 2,
        }
    );
}
