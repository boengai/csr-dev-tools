//! What an output says in the shell's status slot.

use std::future::Future;
use std::task::{Context, Poll, Waker};

use super::*;
use crate::test_support::templates::Templates;

#[component]
fn Reporter(message: Option<String>) -> Element {
    use_late_report(message.as_deref());
    rsx! {}
}

/// What the status slot says after the shell drew `child`, and the effects
/// that settle it ran.
fn slot_after(app: fn() -> Element) -> Vec<String> {
    written_after(VirtualDom::new(app))
}

/// What `dom` writes as it is built, and as the effects and tasks it queued run.
pub(in crate::shells::transformer) fn written_after(mut dom: VirtualDom) -> Vec<String> {
    let mut written = Templates::default();
    dom.rebuild(&mut written);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..4 {
        dom.render_immediate(&mut written);
        match std::pin::pin!(dom.wait_for_work()).poll(&mut context) {
            Poll::Ready(()) | Poll::Pending => {}
        }
    }
    written.written
}

#[test]
fn an_error_an_output_reports_reaches_the_shells_slot() {
    let written = slot_after(|| {
        let late = use_late_error();
        rsx! {
            p { "{late:?}" }
            Reporter { message: Some("No svg".to_owned()) }
        }
    });
    assert!(
        written.contains(&"Some(\"No svg\")".to_owned()),
        "{written:?}"
    );
}

#[test]
fn an_output_with_nothing_to_report_leaves_the_slot_empty() {
    let written = slot_after(|| {
        let late = use_late_error();
        rsx! {
            p { "{late:?}" }
            Reporter { message: None }
        }
    });
    assert!(
        !written.iter().any(|text| text.contains("Some")),
        "{written:?}"
    );
}

/// In a place with no shell, an output says nothing and does not fail.
#[test]
fn an_output_with_no_shell_reports_to_nobody() {
    let written = slot_after(|| {
        rsx! {
            Reporter { message: Some("No svg".to_owned()) }
        }
    });
    assert!(written.is_empty(), "{written:?}");
}
