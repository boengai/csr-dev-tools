//! What the grid and its cards share: the gesture, what is announced, the
//! cards' places, and what each outcome of an event does. The events that make
//! those outcomes are in `events.rs`.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::html::MountedData;
use dioxus::prelude::*;

use super::gesture::{Gesture, Outcome};
use super::layout::Rect;
use super::{Move, SortableItem};

/// What tells the grids' ids apart: a card names its instructions by one.
static INSTANCES: AtomicU32 = AtomicU32::new(0);

/// dnd-kit's default instructions for a draggable item, kept word for word.
pub(super) const INSTRUCTIONS: &str = "To pick up a draggable item, press the space bar. While dragging, use the arrow keys to move the item. Press space again to drop the item in its new position, or press escape to cancel.";

/// How a card is shown while a card is being dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Motion {
    pub(super) offset: (f64, f64),
    /// This is the card that is dragged.
    pub(super) held: bool,
    /// The dragged card follows a pointer: it has no transition, since a style
    /// that follows the pointer is input and not motion (ADR-0034 §6).
    pub(super) by_pointer: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) instance: u32,
    pub(super) items: ReadSignal<Vec<SortableItem>>,
    pub(super) on_move: EventHandler<Move>,
    pub(super) gesture: Signal<Gesture>,
    pub(super) announcement: Signal<String>,
    /// The card whose handle is to take focus again once the owner has put the
    /// cards in their new order: the browser drops focus from a node it moves.
    pub(super) refocus: Signal<Option<String>>,
    cards: Signal<HashMap<String, Rc<MountedData>>>,
}

pub(super) fn use_grid(items: ReadSignal<Vec<SortableItem>>, on_move: EventHandler<Move>) -> Grid {
    Grid {
        instance: use_hook(|| INSTANCES.fetch_add(1, Ordering::Relaxed)),
        items,
        on_move,
        gesture: use_signal(Gesture::default),
        announcement: use_signal(String::new),
        refocus: use_signal(|| None),
        cards: use_signal(HashMap::new),
    }
}

impl Grid {
    /// The id of the element that holds the instructions.
    pub(super) fn instructions_id(&self) -> String {
        format!("sortable-grid-{}-instructions", self.instance)
    }

    pub(super) fn register(mut self, id: &str, card: Rc<MountedData>) {
        self.cards.write().insert(id.to_owned(), card);
    }

    pub(super) fn forget(mut self, id: &str) {
        self.cards.write().remove(id);
    }

    pub(super) fn index_of(&self, id: &str) -> Option<usize> {
        self.items.peek().iter().position(|item| item.id == id)
    }

    pub(super) fn ids(&self) -> Vec<String> {
        self.items
            .peek()
            .iter()
            .map(|item| item.id.clone())
            .collect()
    }

    fn label(&self, index: usize) -> String {
        self.items
            .peek()
            .get(index)
            .map_or_else(String::new, |item| item.label.clone())
    }

    /// How the card with this id is shown now: `None` when no card is dragged,
    /// and for a card that was not there when the drag began.
    pub(super) fn motion(&self, id: &str) -> Option<Motion> {
        let gesture = self.gesture.read();
        let drag = gesture.drag()?;
        let index = drag.index_of(id)?;
        Some(Motion {
            offset: drag.offset(index),
            held: index == drag.active,
            by_pointer: drag.mode == super::drag::Mode::Pointer,
        })
    }

    /// Whether the card with this id is the one that is dragged.
    pub(super) fn holds(&self, id: &str) -> bool {
        self.motion(id).is_some_and(|motion| motion.held)
    }

    /// Reads where every card is, in order. `None` when a card is not on the
    /// page, so that nothing is picked up from a grid that is not all there.
    pub(super) async fn measure(self) -> Option<Vec<Rect>> {
        let ids = self.ids();
        let mut rects = Vec::with_capacity(ids.len());
        for id in ids {
            let card = self.cards.peek().get(&id).cloned()?;
            let rect = card.get_client_rect().await.ok()?;
            rects.push(Rect {
                left: rect.origin.x,
                top: rect.origin.y,
                width: rect.size.width,
                height: rect.size.height,
            });
        }
        Some(rects)
    }

    /// Says what happened, and tells the owner of a card that has moved.
    pub(super) fn settle(mut self, outcome: Outcome) {
        let text = match outcome {
            Outcome::Nothing => return,
            Outcome::Picked(active) => {
                format!("Picked up draggable item {}.", self.label(active))
            }
            Outcome::Over { active, over } => format!(
                "Draggable item {} was moved over droppable area {}.",
                self.label(active),
                self.label(over)
            ),
            Outcome::Dropped { from, to } => format!(
                "Draggable item {} was dropped over droppable area {}",
                self.label(from),
                self.label(to)
            ),
            Outcome::Cancelled(active) => format!(
                "Dragging was cancelled. Draggable item {} was dropped.",
                self.label(active)
            ),
        };
        self.announcement.set(text);
        if let Outcome::Dropped { from, to } = outcome
            && from != to
        {
            // Read before the owner is told: its change may write the signal
            // that `items` reads, which a held read would refuse.
            let moved = self.items.peek().get(from).map(|item| item.id.clone());
            if let Some(id) = moved {
                self.refocus.set(Some(id));
                self.on_move.call(Move { from, to });
            }
        }
    }

    /// Gives up a press or a drag whose cards are no longer the owner's, since
    /// the owner added or took one away meanwhile: its indexes would name other
    /// cards. Whether the gesture, if any, is still good.
    pub(super) fn fresh(mut self) -> bool {
        let stale = self
            .gesture
            .peek()
            .ids()
            .is_some_and(|ids| !self.same_cards(ids));
        if stale {
            let outcome = self.gesture.write().cancel();
            self.settle(outcome);
        }
        !stale
    }

    /// Whether `ids` are the owner's cards, in order, now.
    pub(super) fn same_cards(&self, ids: &[String]) -> bool {
        ids.iter().eq(self.items.peek().iter().map(|item| &item.id))
    }
}
