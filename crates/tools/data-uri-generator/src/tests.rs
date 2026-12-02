//! The Tool's entry.

use std::cell::Cell;

use super::*;

thread_local! {
    /// Whether the entry made a view: each test runs on its own thread.
    static MADE: Cell<bool> = const { Cell::new(false) };
}

#[test]
fn the_entry_returns_the_custom_frames_view() {
    // The frame's handler is made in a Dioxus runtime, as the entry is called
    // from one.
    fn app() -> Element {
        MADE.with(|made| made.set(DataUriGeneratorEntry(()).into_element().is_ok()));
        VNode::empty()
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(MADE.with(Cell::get));
}
