//! The sortable item bag, `main`'s `useSortableItems` (`CONTEXT.md` →
//! "Sortable item bag"): the items of a Tool of N files in and one file out, in
//! the order the person put them, and the names of the files it did not take.
//!
//! It does not read a file: the Tool filters what it is given, adds the items
//! it makes and says which names it rejected.

use dioxus::prelude::*;
use platform::file::FileRef;

use crate::primitives::sortable_grid::{Move, SortableItem};

/// What the bag needs to know of an item.
pub trait Entry: Clone + 'static {
    /// Names the item's card. It does not change while the item is in the bag.
    fn id(&self) -> &str;
    /// What a screen reader says of the item: its file name.
    fn label(&self) -> &str;
}

/// The items and the skipped file names of one Tool. It is a handle to two
/// signals, so it is `Copy`, and it ends with the component that made it.
pub struct SortableBag<T: 'static> {
    items: Signal<Vec<T>>,
    skipped: Signal<Vec<String>>,
}

impl<T> Clone for SortableBag<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SortableBag<T> {}

impl<T> PartialEq for SortableBag<T> {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items && self.skipped == other.skipped
    }
}

/// An empty bag, owned by the component that calls it.
pub fn use_sortable_bag<T: Entry>() -> SortableBag<T> {
    SortableBag {
        items: use_signal(Vec::new),
        skipped: use_signal(Vec::new),
    }
}

impl<T: Entry> SortableBag<T> {
    /// The items in order. Reading it in a render subscribes the render.
    pub fn items(&self) -> Vec<T> {
        self.items.read().clone()
    }

    /// The items as the grid wants them.
    pub fn sortable(&self) -> Vec<SortableItem> {
        self.items
            .read()
            .iter()
            .map(|item| SortableItem::new(item.id(), item.label()))
            .collect()
    }

    /// The names of the files that were skipped.
    pub fn skipped(&self) -> Vec<String> {
        self.skipped.read().clone()
    }

    /// Puts `items` after the ones in the bag.
    pub fn add(mut self, items: Vec<T>) {
        self.items.write().extend(items);
    }

    /// Takes the item with this `id` out. Its picture goes with it.
    pub fn remove(mut self, id: &str) {
        self.items.write().retain(|item| item.id() != id);
    }

    /// Changes the item with this `id`, as `updateItem` does.
    pub fn update(mut self, id: &str, change: impl FnOnce(&mut T)) {
        if let Some(item) = self.items.write().iter_mut().find(|item| item.id() == id) {
            change(item);
        }
    }

    /// Does a move the grid told.
    pub fn apply(mut self, change: Move) {
        change.apply(&mut self.items.write());
    }

    /// Names a file the Tool could not use, after the ones already named. A
    /// name already there is not named twice: this is for work that ends later
    /// than the upload did.
    pub fn reject(mut self, name: &str) {
        let mut skipped = self.skipped.write();
        if !skipped.iter().any(|known| known == name) {
            skipped.push(name.to_owned());
        }
    }

    /// Holds `files` to the Tool's `extensions` (`"pdf"`, with no dot, in any
    /// case) and gives back the ones that pass. The names of the others replace
    /// the skipped list, as `main`'s upload does: a person who picks a second
    /// time is told of that pick; no rejection leaves the list as it was.
    pub fn accept(mut self, files: Vec<FileRef>, extensions: &[&str]) -> Vec<FileRef> {
        let (accepted, rejected) = partition(files, FileRef::name, extensions);
        if !rejected.is_empty() {
            self.skipped.set(rejected);
        }
        accepted
    }

    /// Empties the bag, as closing the Tool does.
    pub fn reset(mut self) {
        self.items.write().clear();
        self.skipped.write().clear();
    }
}

/// Splits `files` into the ones whose name ends in one of `extensions`, and the
/// names of the others.
pub(super) fn partition<F>(
    files: Vec<F>,
    name: impl Fn(&F) -> String,
    extensions: &[&str],
) -> (Vec<F>, Vec<String>) {
    let (mut accepted, mut rejected) = (Vec::new(), Vec::new());
    for file in files {
        let name = name(&file);
        if has_extension(&name, extensions) {
            accepted.push(file);
        } else {
            rejected.push(name);
        }
    }
    (accepted, rejected)
}

/// `main`'s `/\.pdf$/i`: the name ends in a dot and one of the extensions.
pub(super) fn has_extension(name: &str, extensions: &[&str]) -> bool {
    let lower = name.to_lowercase();
    extensions.iter().any(|extension| {
        lower
            .strip_suffix(&extension.to_lowercase())
            .is_some_and(|stem| stem.ends_with('.'))
    })
}

/// What the status slot says of the files that were skipped, as `main` does:
/// the count, and each name. `None` when none was.
pub fn skipped_notice(names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let plural = if names.len() == 1 { "" } else { "s" };
    Some(format!(
        "Skipped {} unsupported file{plural}: {}",
        names.len(),
        names.join(", ")
    ))
}
