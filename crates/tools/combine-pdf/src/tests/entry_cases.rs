//! The Tool's entry.

use dioxus::core::Mutation;
use dioxus::prelude::*;

use crate::CombinePdfEntry;

/// A page that says whether the entry made a view.
fn made() -> Element {
    // The frame's handler is made in a Dioxus runtime, as the entry is called
    // from one.
    let view = CombinePdfEntry(()).into_element();
    rsx! {
        p { "{view.is_ok()}" }
    }
}

#[test]
fn the_entry_returns_the_custom_frames_view() {
    let edits = VirtualDom::new(made).rebuild_to_vec().edits;
    let says_true = edits
        .iter()
        .any(|edit| matches!(edit, Mutation::CreateTextNode { value, .. } if value == "true"));
    assert!(says_true);
}
