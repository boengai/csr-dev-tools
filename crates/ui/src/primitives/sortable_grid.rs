#![doc = include_str!("sortable_grid.md")]

mod card;
mod drag;
mod events;
mod gesture;
mod grid;
mod layout;

use dioxus::prelude::*;

pub use self::card::{SortableCard, SortableHandle};
use self::grid::{INSTRUCTIONS, use_grid};

/// One item of the grid: the `id` that names its card, and the `label` that is
/// read out when it is picked up, moved and dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SortableItem {
    pub id: String,
    pub label: String,
}

impl SortableItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// An item taken from the place `from` and put in the place `to`, as the owner
/// is told. Both are indexes into the items as the owner gave them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

impl Move {
    /// Does the move to `items`, which hold the items in the order the owner
    /// gave them (dnd-kit's `arrayMove`). A move outside `items` does nothing.
    pub fn apply<T>(self, items: &mut Vec<T>) {
        if self.from < items.len() && self.to < items.len() {
            let item = items.remove(self.from);
            items.insert(self.to, item);
        }
    }
}

/// A grid of cards that a person puts in order by dragging them, or with the
/// keyboard, as `main`'s dnd-kit grid does. The owner holds the order: it gives
/// the `items` in order, and `on_move` tells it each move to make.
/// `children` are the [`SortableCard`]s, one for each item, in the same order,
/// and may be mixed with cards that are not sortable.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::sortable_grid::{SortableCard, SortableGrid, SortableHandle, SortableItem};
/// fn pages() -> Element {
///     let mut names = use_signal(|| vec!["a.png".to_owned(), "b.png".to_owned()]);
///     rsx! {
///         SortableGrid {
///             items: names().iter().map(|name| SortableItem::new(name, name)).collect::<Vec<_>>(),
///             on_move: move |change: ui::primitives::sortable_grid::Move| {
///                 names.with_mut(|names| change.apply(names));
///             },
///             for name in names() {
///                 SortableCard { key: "{name}", id: "{name}",
///                     SortableHandle { "{name}" }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5).
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::sortable_grid::SortableGrid;
/// fn pages() -> Element {
///     rsx! {
///         SortableGrid { items: vec![], on_move: |_| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn SortableGrid(
    items: ReadSignal<Vec<SortableItem>>,
    on_move: EventHandler<Move>,
    children: Element,
) -> Element {
    let grid = use_grid(items, on_move);
    use_context_provider(|| grid);
    // A drag whose cards are no longer the owner's is given up at once, and not
    // when the next event finds it out.
    use_effect(move || {
        items.read();
        grid.fresh();
    });
    rsx! {
        div {
            class: "flex flex-wrap gap-3",
            onkeydown: move |event| grid.escape(&event),
            {children}
            div { class: "hidden", id: grid.instructions_id(), "{INSTRUCTIONS}" }
            div {
                class: "sr-only",
                role: "status",
                "aria-live": "assertive",
                "aria-atomic": "true",
                "{grid.announcement}"
            }
        }
    }
}

#[cfg(test)]
mod tests;
