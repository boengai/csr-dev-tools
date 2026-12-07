//! The cases of `main`'s component specs, drawn without a browser.

mod dom;
mod export_cases;
mod import_cases;
mod list_cases;
mod side_panel_cases;
mod table_cases;

use super::*;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    thread_local! {
        static DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    fn app() -> Element {
        DRAWN.with(|drawn| drawn.set(DbDiagramEntry(()).into_element().is_ok()));
        VNode::empty()
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(DRAWN.with(std::cell::Cell::get));
}
