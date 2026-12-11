//! The body in a running app: what the page says when the editors cannot be made.
//! The host has no browser, so its bridge never loads, which is the failure.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use super::page::Page;
use crate::playground::Playground;

fn app() -> Element {
    rsx! {
        Playground {}
    }
}

/// The page after the body's first effects have run and the tasks that were
/// ready have finished: the mount ended in its error.
fn settled() -> Page {
    let mut page = Page::default();
    let mut vdom = VirtualDom::new(app);
    vdom.rebuild(&mut page);
    for _ in 0..8 {
        let ready = {
            let mut wait = pin!(vdom.wait_for_work());
            matches!(
                wait.as_mut().poll(&mut Context::from_waker(Waker::noop())),
                Poll::Ready(())
            )
        };
        vdom.render_immediate(&mut page);
        if !ready {
            break;
        }
    }
    page
}

#[test]
fn editors_that_cannot_be_made_are_the_status_slots_error() {
    let page = settled();
    assert!(page.texts.iter().any(|text| {
        text.starts_with("The code editor could not be loaded.")
            && text.ends_with("(no browser to load a bridge in)")
    }));
    let alerts = page
        .attrs("role")
        .into_iter()
        .filter(|role| *role == "alert");
    assert_eq!(alerts.count(), 1);
}
