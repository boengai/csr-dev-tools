//! The Tool's entry, and where its tests are.

use super::*;

mod hashing_cases;
mod job_cases;
mod page;
mod view_cases;
mod worker_cases;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    thread_local! {
        static DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    fn app() -> Element {
        DRAWN.with(|drawn| drawn.set(BcryptHasherEntry(()).into_element().is_ok()));
        VNode::empty()
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(DRAWN.with(std::cell::Cell::get));
}

/// A `$2b$` hash at cost 10, as the worker's PR (#845) recorded one.
pub(crate) const HASH: &str = "$2b$10$xOQ2fOG3VOOh7LJ5KpoI8eMNFFpAaAsTpZ6cLdjS7H0LYJB0rPPuG";
