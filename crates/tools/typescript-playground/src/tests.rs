//! The Tool's entry, and where its tests are.

use super::*;

mod diagnostics_cases;
mod emit_cases;
mod mount_cases;
mod page;
mod sample_cases;
mod view_cases;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    thread_local! {
        static DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    fn app() -> Element {
        DRAWN.with(|drawn| drawn.set(TypescriptPlaygroundEntry(()).into_element().is_ok()));
        VNode::empty()
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(DRAWN.with(std::cell::Cell::get));
}
