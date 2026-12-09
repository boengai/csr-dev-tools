//! The model's pin, and what `main`'s `BackgroundRemover` draws and does.

use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::TemplateNode;
use platform::worker::{Payload, WorkerError};
use ui::shells::file_processor::{ResultView, Source};

use logic_background_remover::{FAILED, MAX_FILE_BYTES};

use super::*;
use crate::kept::{self, Cut, Pending};
use crate::remove::{BAD_ANSWER, TOO_LARGE, UNDECODED, cutout, prepare, shown};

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

/// What the Tool did to the worker, in order.
#[derive(Default)]
struct Worker {
    begun: Cell<u32>,
    stopped: Cell<u32>,
    log: std::cell::RefCell<Vec<&'static str>>,
}

impl Worker {
    /// Asks for `source`'s removal, counting the ones begun and the ones stopped.
    fn ask(&self, source: &Rc<Source>) -> Pending {
        kept::of(
            source,
            |_, _| {
                self.begun.set(self.begun.get() + 1);
                self.log.borrow_mut().push("begin");
            },
            || {
                self.stopped.set(self.stopped.get() + 1);
                self.log.borrow_mut().push("stop");
            },
        )
    }

    /// The dialog closes.
    fn close(&self) {
        kept::forget(|| {
            self.stopped.set(self.stopped.get() + 1);
            self.log.borrow_mut().push("stop");
        });
    }
}

#[test]
fn one_removal_serves_every_run_of_a_file_until_the_dialog_closes() {
    let (first, other) = (Rc::new(source((1, 1))), Rc::new(source((1, 1))));
    let worker = Worker::default();
    let mut waiting = worker.ask(&first);
    assert_eq!(poll(&mut waiting), Poll::Pending);
    // Under way, and once done: the same one.
    let mut again = worker.ask(&first);
    waiting.finish(Ok(Rc::from(&b"png"[..])));
    assert_eq!(poll(&mut again), Poll::Ready(Ok(Rc::from(&b"png"[..]))));
    worker.ask(&first);
    assert_eq!(worker.begun.get(), 1);
    // Another file, then the first again: each is removed anew.
    worker.ask(&other).finish(Ok(Rc::from(&b"png"[..])));
    worker.ask(&first);
    assert_eq!(worker.begun.get(), 3);
    worker.close();
    worker.ask(&first);
    assert_eq!(worker.begun.get(), 4);
}

#[test]
fn a_removal_that_failed_is_tried_again() {
    let file = Rc::new(source((1, 1)));
    let worker = Worker::default();
    worker.ask(&file).finish(Err("no model".to_owned()));
    worker.ask(&file);
    assert_eq!(worker.begun.get(), 2);
    assert_eq!(worker.stopped.get(), 0, "it had ended: nothing to stop");
}

/// Choosing another photo while one is processed: the worker would finish the old
/// one first, so it is stopped, and before the new one is asked for, or the stop
/// would end the new one.
#[test]
fn another_image_stops_the_removal_under_way_before_the_new_one_begins() {
    let (first, other) = (Rc::new(source((1, 1))), Rc::new(source((1, 1))));
    let worker = Worker::default();
    let mut old = worker.ask(&first);
    assert_eq!(poll(&mut old), Poll::Pending);
    worker.ask(&other);
    assert_eq!(*worker.log.borrow(), ["begin", "stop", "begin"]);
}

/// A change of background asks for the same image again: it waits for the removal
/// under way and does not stop it.
#[test]
fn a_change_of_background_does_not_stop_the_removal() {
    let file = Rc::new(source((1, 1)));
    let worker = Worker::default();
    worker.ask(&file);
    worker.ask(&file);
    worker.ask(&file);
    assert_eq!(*worker.log.borrow(), ["begin"]);
}

#[test]
fn a_removal_that_ended_is_not_stopped_for_the_next_image() {
    let (first, other) = (Rc::new(source((1, 1))), Rc::new(source((1, 1))));
    let worker = Worker::default();
    worker.ask(&first).finish(Ok(Rc::from(&b"png"[..])));
    worker.ask(&other);
    assert_eq!(*worker.log.borrow(), ["begin", "begin"]);
}

/// The dialog closing: the removal that nobody will ask for is stopped, so that
/// the worker is free, and the model is not held for a removal that is lost.
#[test]
fn closing_the_dialog_stops_the_removal_under_way() {
    let file = Rc::new(source((1, 1)));
    let worker = Worker::default();
    worker.ask(&file);
    worker.close();
    assert_eq!(*worker.log.borrow(), ["begin", "stop"]);
    // Nothing is kept, so a second close has nothing to stop.
    worker.close();
    assert_eq!(worker.stopped.get(), 1);
}

#[test]
fn closing_the_dialog_after_the_removal_ended_stops_nothing() {
    let file = Rc::new(source((1, 1)));
    let worker = Worker::default();
    worker.ask(&file).finish(Ok(Rc::from(&b"png"[..])));
    worker.close();
    assert_eq!(worker.stopped.get(), 0);
}

/// The status slot says `main`'s sentence for a failure of the image, and the
/// model's own reason, with how to retry, when the model could not be loaded.
#[test]
fn a_model_that_did_not_load_says_why_and_how_to_retry() {
    assert_eq!(
        shown("Failed to load the model: no data arrived for 30 seconds"),
        "Failed to load the model: no data arrived for 30 seconds. Change the background or add the image again to retry."
    );
    for reason in [
        UNDECODED,
        TOO_LARGE,
        BAD_ANSWER,
        "Worker failed",
        "out of memory",
    ] {
        assert_eq!(shown(reason), FAILED, "{reason}");
    }
}

/// The picker takes no file over the limit, and the limit is under what a
/// photograph of the most pixels the Tool takes holds as a PNG or a JPEG.
#[test]
fn the_picked_file_is_bounded() {
    assert_eq!(MAX_FILE_BYTES, 64 * 1024 * 1024);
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
