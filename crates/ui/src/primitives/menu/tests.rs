use std::cell::RefCell;

use super::*;

pub(super) fn item(label: &str) -> MenuItem {
    MenuItem::new(label, |()| {})
}

thread_local! {
    /// What a component saw while it rendered. A test runs on a thread of its
    /// own, so the notes are its own. Assertions are made after the render:
    /// a component is a function that returns a `Result`.
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn note(text: impl Into<String>) {
    NOTES.with_borrow_mut(|notes| notes.push(text.into()));
}

pub(super) fn render(app: fn() -> Element) -> Vec<String> {
    NOTES.with_borrow_mut(Vec::clear);
    drop(VirtualDom::new(app).rebuild_to_vec());
    NOTES.with_borrow(Clone::clone)
}

mod flow;
mod render;
