//! The model's pin, and what `main`'s `BackgroundRemover` draws and does.

use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::TemplateNode;
use platform::worker::{Payload, WorkerError};
use ui::shells::file_processor::{ResultView, Source};

use super::*;
use crate::kept::{self, Cut, Pending};
use crate::remove::{BAD_ANSWER, TOO_LARGE, UNDECODED, cutout, prepare};

/// `Xenova/modnet`'s `onnx/model.onnx` (fp32) at revision
/// `fa2fa546052fba4c08921230a26cc69a333fca12`. Moving it is a PR that changes the
/// file, this and ADR-0033's amendment of 2026-11-29 together.
const MODEL_SHA256: &str = "07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9";

/// Read from disk when the test runs, which keeps 25 MiB out of the binary.
fn asset(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(name);
    std::fs::read(path).unwrap()
}

#[test]
fn the_committed_model_is_the_pinned_one() {
    let model = asset("modnet.onnx");
    assert_eq!(model.len(), 25_888_640);
    let sum = logic_shared::bytes_to_hex(&logic_shared::sha256::compute(&model));
    assert_eq!(sum, MODEL_SHA256);
}

#[test]
fn the_licence_beside_it_names_both_sources_and_holds_the_apache_text() {
    let licence = String::from_utf8(asset("LICENSES/modnet.LICENSE.txt")).unwrap();
    for part in [
        "Xenova/modnet",
        "https://github.com/ZHKKKe/MODNet",
        MODEL_SHA256,
        "Apache License",
        "Version 2.0, January 2004",
        "END OF TERMS AND CONDITIONS",
    ] {
        assert!(licence.contains(part), "{part}");
    }
}

fn source((width, height): (u32, u32)) -> Source {
    Source::new(
        "photo.png".to_owned(),
        4,
        "image/png".to_owned(),
        Rc::from(&b"fake"[..]),
        (width, height),
        None,
    )
}

#[test]
fn an_image_too_large_or_not_decoded_is_not_sent() {
    assert_eq!(prepare(&source((8192, 8193))), Err(TOO_LARGE.to_owned()));
    // A file the browser could not decode has no size and no image.
    assert_eq!(prepare(&source((0, 0))), Err(UNDECODED.to_owned()));
}

/// `main`: "rejects with the worker error message".
#[test]
fn a_run_the_worker_refuses_fails_with_its_message() {
    assert_eq!(
        cutout(Err(WorkerError::Handler("model fetch failed".to_owned()))),
        Err("model fetch failed".to_owned())
    );
    assert_eq!(
        cutout(Err(WorkerError::Failed(String::new()))),
        Err("Worker failed".to_owned())
    );
}

#[test]
fn only_the_bytes_of_a_cut_out_are_one() {
    let reply = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 9, 8, 7, 6];
    let cut = cutout(Ok(Payload::bytes(reply))).unwrap();
    assert_eq!((cut.width, cut.height, cut.rgba), (1, 1, vec![9, 8, 7, 6]));
    for reply in [Payload::bytes(vec![0; 3]), Payload::text("done")] {
        assert_eq!(cutout(Ok(reply)), Err(BAD_ANSWER.to_owned()));
    }
}

fn poll(pending: &mut Pending) -> Poll<Cut> {
    pin!(pending).poll(&mut Context::from_waker(Waker::noop()))
}

/// Asks for `source`'s removal, counting the ones begun.
fn ask(source: &Rc<Source>, begun: &Cell<u32>) -> Pending {
    kept::of(source, |_, _| begun.set(begun.get() + 1))
}

#[test]
fn one_removal_serves_every_run_of_a_file_until_the_dialog_closes() {
    let (first, other) = (Rc::new(source((1, 1))), Rc::new(source((1, 1))));
    let begun = Cell::new(0);
    let mut waiting = ask(&first, &begun);
    assert_eq!(poll(&mut waiting), Poll::Pending);
    // Under way, and once done: the same one.
    let mut again = ask(&first, &begun);
    waiting.finish(Ok(Rc::from(&b"png"[..])));
    assert_eq!(poll(&mut again), Poll::Ready(Ok(Rc::from(&b"png"[..]))));
    ask(&first, &begun);
    assert_eq!(begun.get(), 1);
    // Another file, then the first again: each is removed anew.
    ask(&other, &begun);
    ask(&first, &begun);
    assert_eq!(begun.get(), 3);
    kept::forget();
    ask(&first, &begun);
    assert_eq!(begun.get(), 4);
}

#[test]
fn a_removal_that_failed_is_tried_again() {
    let file = Rc::new(source((1, 1)));
    let begun = Cell::new(0);
    ask(&file, &begun).finish(Err("no model".to_owned()));
    ask(&file, &begun);
    assert_eq!(begun.get(), 2);
}

#[test]
fn a_download_is_background_removed_png_whatever_the_file_was() {
    let file = FileOutput {
        mime_type: "image/png".to_owned(),
        bytes: Vec::new(),
    };
    assert_eq!(
        name(&file, &source((1, 1)), &Controls::initial()),
        "background-removed.png"
    );
}

#[test]
fn each_file_starts_transparent_with_red_for_custom() {
    let controls = Controls::initial();
    assert_eq!(controls.background, Background::Transparent);
    assert_eq!(controls.colour, "#ff0000");
}

/// The words a view is written with, which its template holds.
fn words(node: &TemplateNode, found: &mut Vec<&'static str>) {
    match node {
        TemplateNode::Text { text } => found.push(text),
        TemplateNode::Element { children, .. } => {
            children.iter().for_each(|child| words(child, found));
        }
        TemplateNode::Dynamic { .. } => {}
    }
}

#[test]
fn a_run_awaited_says_the_background_is_being_removed() {
    let source = source((1, 1));
    let view = draw_result(&ResultView {
        source: &source,
        pending: true,
        result: None,
        url: None,
    })
    .unwrap();
    let mut found = Vec::new();
    view.template
        .roots
        .iter()
        .for_each(|root| words(root, &mut found));
    assert_eq!(found, ["Removing background..."]);
}
