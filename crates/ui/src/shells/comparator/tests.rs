//! The pipeline a Comparator Tool runs, what the shell saves, and what it
//! draws. A native test has no timers, so a debounce runs at once there: the
//! 300 ms is the browser run's to prove.

mod drawing;
mod pipeline;
mod saving;
mod shell;

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use persist::{MemoryStore, Store};

use super::diff::Diff;
use super::run::{Compare, Open, use_compare};
use super::saved::{Fields, Saving, open};

/// Where a test's Tool saves its texts.
pub(super) const KEY: &str = "csr-dev-tools-text-diff";

thread_local! {
    /// The store a test's Tool saves in: each test runs on its own thread.
    pub(super) static STORE: Rc<MemoryStore> = Rc::default();
    /// How many times the Tool's `compute` ran.
    static COMPUTED: Cell<usize> = const { Cell::new(0) };
}

fn open_test(key: &'static str) -> (Rc<Saving>, Fields) {
    open(STORE.with(Rc::clone), key)
}

/// A diff that says what it was given, refuses a modified text with `!!`, and
/// notes one with `?`.
pub(super) fn compute(original: &str, modified: &str) -> Result<Diff, String> {
    COMPUTED.with(|computed| computed.set(computed.get() + 1));
    if modified.contains("!!") {
        return Err("no bangs".to_owned());
    }
    Ok(Diff {
        rows: Vec::new(),
        unified: format!("{original}>{modified}"),
        notices: if modified.contains('?') {
            vec!["maybe".to_owned()]
        } else {
            Vec::new()
        },
    })
}

fn computed() -> usize {
    COMPUTED.with(Cell::get)
}

/// Where the test component leaves its `Compare`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Compare>>>);

/// A `Compare` in a mounted component that saves in [`STORE`].
fn mount() -> (VirtualDom, Compare) {
    mount_in(open_test)
}

/// [`mount`] for a Tool that saves where `open` says.
fn mount_in(open: Open) -> (VirtualDom, Compare) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let compare = use_compare(compute, use_context::<Open>(), KEY);
        use_context::<Kept>().0.set(Some(compare));
        rsx! {}
    })
    .with_root_context(kept.clone())
    .with_root_context(open);
    vdom.rebuild_in_place();
    let compare = kept.0.get().unwrap();
    (vdom, compare)
}

/// Saves `text` under [`KEY`], as a Tool that was closed left it.
fn saved(text: &str) -> Rc<MemoryStore> {
    let store = STORE.with(Rc::clone);
    store.set(KEY, text).unwrap();
    store
}
