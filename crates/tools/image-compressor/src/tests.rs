//! What `main`'s `ImageCompressor.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::Mutation;
use dioxus::prelude::*;
use ui::shells::file_processor::{FileOutput, ResultView, Source};

use super::*;

fn source(size: u64, dims: (u32, u32)) -> Source {
    Source::new(
        "photo.jpg".to_owned(),
        size,
        "image/jpeg".to_owned(),
        Rc::from(&b"x"[..]),
        dims,
        None,
    )
}

fn texts(edits: Vec<Mutation>) -> Vec<String> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

fn shown(app: fn(Rc<Source>) -> Element, source: Source) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(app, Rc::new(source));
    texts(dom.rebuild_to_vec().edits)
}

fn file(len: usize) -> FileOutput {
    FileOutput {
        mime_type: "image/jpeg".to_owned(),
        bytes: vec![0; len],
    }
}

#[test]
fn the_original_says_its_name_its_pixels_and_its_file_size() {
    let shown = shown(|source| draw_source(&source), source(2048, (64, 32)));
    assert_eq!(shown, ["photo.jpg — 64x32 — 2.0 KB"]);
}

/// `main` shows the pixels only once the image has loaded.
#[test]
fn an_image_of_no_known_size_is_shown_without_one() {
    let shown = shown(|source| draw_source(&source), source(512, (0, 0)));
    assert_eq!(shown, ["photo.jpg — 512 B"]);
}

fn result(source: &Source, made: Option<usize>, pending: bool) -> Element {
    let file = made.map(file);
    draw_result(&ResultView {
        source,
        pending,
        result: file.as_ref(),
        url: file.as_ref().map(|_| "blob:x"),
    })
}

fn result_texts(made: Option<usize>, pending: bool) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(
        move |source: Rc<Source>| result(&source, made, pending),
        Rc::new(source(5120, (8, 8))),
    );
    texts(dom.rebuild_to_vec().edits)
}

#[test]
fn a_smaller_result_says_the_sizes_and_the_saving() {
    let shown = result_texts(Some(2048), false);
    assert!(shown.contains(&"5.0 KB → 2.0 KB".to_owned()), "{shown:?}");
    assert!(shown.contains(&"60% smaller".to_owned()), "{shown:?}");
}

#[test]
fn a_result_that_is_not_smaller_says_no_reduction() {
    let shown = result_texts(Some(6000), false);
    assert_eq!(shown, ["5.0 KB → 5.9 KB"]);
}

#[test]
fn with_no_result_it_says_what_it_waits_for() {
    assert!(result_texts(None, true).contains(&"Compressing…".to_owned()));
    assert!(result_texts(None, false).contains(&"Pick a quality to compress.".to_owned()));
}

#[test]
fn the_download_keeps_the_type_of_the_source() {
    let controls = Controls { quality: 80.0 };
    let webp = FileOutput {
        mime_type: "image/webp".to_owned(),
        bytes: Vec::new(),
    };
    assert_eq!(
        name(&webp, &source(1, (1, 1)), &controls),
        "compressed-photo.webp"
    );
    assert_eq!(
        name(&file(1), &source(1, (1, 1)), &controls),
        "compressed-photo.jpg"
    );
}

#[test]
fn the_control_is_labelled_with_its_quality() {
    let mut dom = VirtualDom::new_with_props(
        |controls: Controls| draw_controls(&controls, Callback::new(|_| {})),
        Controls { quality: 80.0 },
    );
    let shown = texts(dom.rebuild_to_vec().edits);
    assert!(shown.contains(&"Quality (80)".to_owned()), "{shown:?}");
}

/// A file the browser could not decode has no image: the run says so, and the
/// status slot shows `main`'s label.
#[test]
fn a_file_with_no_decoded_image_fails_to_compress() {
    let mut run = pin!(compress(
        Rc::new(source(1, (0, 0))),
        Controls { quality: 80.0 }
    ));
    let Poll::Ready(made) = run.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        unreachable!("nothing waits for the browser")
    };
    assert_eq!(
        made,
        Err("Image loading failed: Failed to load image".to_owned())
    );
}
