//! A drag that is under way: which card, where it would land, and where every
//! card is shown meanwhile (dnd-kit's `rectSortingStrategy`).

use std::collections::HashMap;

use super::layout::{Arrow, Rect, closest_center, step};

/// What moves the dragged card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Pointer,
    Keyboard,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Drag {
    pub(super) mode: Mode,
    /// The ids of the cards, in order, as the drag began. A drop is told to the
    /// owner only while they are still the owner's.
    pub(super) ids: Vec<String>,
    /// Where each id stands in `ids`, so that a card finds its place at once.
    index: HashMap<String, usize>,
    /// The pointer that drags the card, when a pointer does.
    pointer: Option<i32>,
    pub(super) rects: Vec<Rect>,
    pub(super) active: usize,
    /// The card whose place the dragged one is over, or the dragged card itself.
    pub(super) over: usize,
    /// Where the pointer was when the drag began, and how far it has moved.
    origin: (f64, f64),
    delta: (f64, f64),
}

impl Drag {
    pub(super) fn by_pointer(
        pointer: i32,
        ids: Vec<String>,
        rects: Vec<Rect>,
        active: usize,
        origin: (f64, f64),
        at: (f64, f64),
    ) -> Self {
        let mut drag = Self {
            mode: Mode::Pointer,
            index: indexed(&ids),
            pointer: Some(pointer),
            ids,
            rects,
            active,
            over: active,
            origin,
            delta: (0.0, 0.0),
        };
        drag.pointer_to(at);
        drag
    }

    pub(super) fn by_keyboard(ids: Vec<String>, rects: Vec<Rect>, active: usize) -> Self {
        Self {
            mode: Mode::Keyboard,
            index: indexed(&ids),
            pointer: None,
            ids,
            rects,
            active,
            over: active,
            origin: (0.0, 0.0),
            delta: (0.0, 0.0),
        }
    }

    /// Whether `pointer` is the one that drags the card.
    pub(super) fn is_dragged_by(&self, pointer: i32) -> bool {
        self.pointer == Some(pointer)
    }

    /// The place of the card with this id, as the drag began.
    pub(super) fn index_of(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }

    /// The pointer is at `at`. Whether the card it is over has changed.
    pub(super) fn pointer_to(&mut self, at: (f64, f64)) -> bool {
        self.delta = (at.0 - self.origin.0, at.1 - self.origin.1);
        let Some(held) = self.rects.get(self.active) else {
            return false;
        };
        let centre = (
            held.left + held.width / 2.0 + self.delta.0,
            held.top + held.height / 2.0 + self.delta.1,
        );
        let over = closest_center(&self.rects, centre).unwrap_or(self.active);
        let changed = over != self.over;
        self.over = over;
        changed
    }

    /// An arrow key: the dragged card goes to the nearest card that way. Whether
    /// the card it is over has changed.
    pub(super) fn key_to(&mut self, key: Arrow) -> bool {
        let (Some(held), Some(place)) = (self.rects.get(self.active), self.rects.get(self.over))
        else {
            return false;
        };
        let held = held.at(*place);
        match step(&self.rects, held, self.over, key) {
            Some(next) => {
                self.over = next;
                true
            }
            None => false,
        }
    }

    /// How far the card at `index` is shown from where it stands: the dragged
    /// card follows the pointer, or sits in the place it is over, and the cards
    /// between it and that place each move one place to make room.
    pub(super) fn offset(&self, index: usize) -> (f64, f64) {
        let (active, over) = (self.active, self.over);
        if index == active {
            return match self.mode {
                Mode::Pointer => self.delta,
                Mode::Keyboard => self.shift(index, over),
            };
        }
        let place = if active < over && index > active && index <= over {
            index - 1
        } else if over < active && index >= over && index < active {
            index + 1
        } else {
            return (0.0, 0.0);
        };
        self.shift(index, place)
    }

    fn shift(&self, from: usize, to: usize) -> (f64, f64) {
        match (self.rects.get(from), self.rects.get(to)) {
            (Some(from), Some(to)) => from.offset_to(*to),
            _ => (0.0, 0.0),
        }
    }
}

fn indexed(ids: &[String]) -> HashMap<String, usize> {
    ids.iter()
        .enumerate()
        .map(|(index, id)| (id.clone(), index))
        .collect()
}
