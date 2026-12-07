//! A download outlives its button, and a failed preview offers no repair.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::task::{Poll, Waker};

use super::*;
use crate::shells::transformer::markup::diagram::output::{start, unrepairable};

thread_local! {
    static SHOWN: Cell<bool> = const { Cell::new(true) };
    static READY: Cell<bool> = const { Cell::new(false) };
    static MADE: Cell<bool> = const { Cell::new(false) };
    static WAITING: RefCell<Option<Waker>> = const { RefCell::new(None) };
}

/// A file whose bytes arrive when the test says so.
const SLOW: DiagramFile = DiagramFile {
    label: "SVG",
    filename: "slow.svg",
    mime_type: "image/svg+xml",
    bytes: |_| {
        Box::pin(poll_fn(|context| {
            if READY.get() {
                MADE.set(true);
                return Poll::Ready(Ok(Vec::new()));
            }
            WAITING.set(Some(context.waker().clone()));
            Poll::Pending
        }))
    },
};

#[component]
fn Pressed() -> Element {
    let busy = use_signal(|| true);
    use_resource(move || async move {
        if let Ok(svg) = sanitize_markup("", "").await {
            start(&SLOW, svg, busy);
        }
    });
    rsx! {}
}

#[test]
fn a_download_still_arrives_after_its_button_is_gone() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            if SHOWN.get() {
                Pressed {}
            }
        }
    });
    dom.rebuild_in_place();
    settle(&mut dom);
    SHOWN.set(false);
    dom.mark_dirty(ScopeId::APP);
    settle(&mut dom);
    READY.set(true);
    if let Some(waker) = WAITING.take() {
        waker.wake();
    }
    settle(&mut dom);
    assert!(MADE.get());
}

#[test]
fn a_failure_of_the_panes_own_pass_is_not_the_sources() {
    for error in [
        BridgeError::Engine("threw".to_owned()),
        BridgeError::Load("threw".to_owned()),
    ] {
        assert_eq!(unrepairable(error), BridgeError::Load("threw".to_owned()));
    }
}
