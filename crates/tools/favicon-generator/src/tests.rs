//! What `main`'s `FaviconGenerator.tsx` draws and does, and the Tool's props.

use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::core::Mutation;
use dioxus::prelude::*;
use ui::shells::file_processor::Source;

use super::*;
use crate::make::generate;

fn source(dims: (u32, u32)) -> Source {
    Source::new(
        "logo.png".to_owned(),
        10,
        "image/png".to_owned(),
        Rc::from(&b"x"[..]),
        dims,
        None,
    )
}

/// The text the app writes when it first renders `app` with `source`.
fn rendered(app: fn(Rc<Source>) -> Element, source: Source) -> Vec<String> {
    let mut dom = VirtualDom::new_with_props(app, Rc::new(source));
    let mut written = Vec::new();
    for edit in dom.rebuild_to_vec().edits {
        if let Mutation::CreateTextNode { value, .. } = edit {
            written.push(value);
        }
    }
    written
}

#[test]
fn the_source_says_its_name_and_its_pixels() {
    let shown = rendered(|source| draw_source(&source), source((64, 32)));
    assert_eq!(shown, ["logo.png — 64x32"]);
}

/// `main` says the natural size even when it is nothing.
#[test]
fn an_image_of_no_size_still_says_so() {
    let shown = rendered(|source| draw_source(&source), source((0, 0)));
    assert_eq!(shown, ["logo.png — 0x0"]);
}

/// A file the browser did not decode has no image: the run says so, and the
/// status slot shows `main`'s label.
#[test]
fn a_file_with_no_decoded_image_makes_no_favicons() {
    let one = source((0, 0));
    let mut run = pin!(generate(&one));
    let Poll::Ready(made) = run.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        unreachable!("nothing waits for the browser")
    };
    assert_eq!(
        made,
        Err("Image loading failed: Failed to load image".to_owned())
    );
}

#[test]
fn the_zip_is_a_store_mode_archive_of_the_files() {
    let zipped = zip(&[("a.png", b"abc"), ("b.png", b"")], 1_764_000_000_000).unwrap();
    assert_eq!(&zipped[..4], b"PK\x03\x04");
    assert!(zipped.windows(5).any(|name| name == b"a.png"));
    assert!(zipped.windows(3).any(|body| body == b"abc"));
}
