//! Where the cards are, and which one a move lands on: dnd-kit's
//! `closestCenter` for a pointer, and `sortableKeyboardCoordinates` with
//! `closestCorners` for an arrow key. Pure, so that it is tested without a
//! browser.

/// A card's box, in the page's pixels, as read when the drag began.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rect {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

/// An arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

impl Rect {
    fn center(self) -> (f64, f64) {
        (self.left + self.width / 2.0, self.top + self.height / 2.0)
    }

    /// Top left, top right, bottom left, bottom right.
    fn corners(self) -> [(f64, f64); 4] {
        let (right, bottom) = (self.left + self.width, self.top + self.height);
        [
            (self.left, self.top),
            (right, self.top),
            (self.left, bottom),
            (right, bottom),
        ]
    }

    /// This box, with its top left corner moved to `other`'s: where a card
    /// stands when it has taken another's place.
    pub(super) fn at(self, other: Self) -> Self {
        Self {
            left: other.left,
            top: other.top,
            ..self
        }
    }

    /// How far `other`'s top left corner is from this one's.
    pub(super) fn offset_to(self, other: Self) -> (f64, f64) {
        (other.left - self.left, other.top - self.top)
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The index of the smallest value, the first of any that tie.
fn least(values: impl Iterator<Item = f64>) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, value) in values.enumerate() {
        if best.is_none_or(|(_, smallest)| value < smallest) {
            best = Some((index, value));
        }
    }
    best.map(|(index, _)| index)
}

/// The index of the card whose centre is nearest to `point`, the first of any
/// that tie (`closestCenter`).
pub(super) fn closest_center(rects: &[Rect], point: (f64, f64)) -> Option<usize> {
    least(rects.iter().map(|rect| distance(rect.center(), point)))
}

/// The card an arrow key moves to from the card at `from`. `held` is the
/// dragged card's box, standing in `from`'s place. Of the cards that lie
/// further the way the key points, it is the one whose four corners are nearest
/// to `held`'s on average (`sortableKeyboardCoordinates` over `closestCorners`).
/// `None` when no card lies that way.
pub(super) fn step(rects: &[Rect], held: Rect, from: usize, key: Arrow) -> Option<usize> {
    let ahead = |rect: &Rect| match key {
        Arrow::Down => held.top < rect.top,
        Arrow::Up => held.top > rect.top,
        Arrow::Left => held.left > rect.left,
        Arrow::Right => held.left < rect.left,
    };
    let held_corners = held.corners();
    let spread = |rect: &Rect| {
        let total: f64 = rect
            .corners()
            .iter()
            .zip(held_corners)
            .map(|(a, b)| distance(*a, b))
            .sum();
        total / 4.0
    };
    let candidates: Vec<usize> = rects
        .iter()
        .enumerate()
        .filter(|(index, rect)| *index != from && ahead(rect))
        .map(|(index, _)| index)
        .collect();
    let nearest = least(candidates.iter().map(|&index| spread(&rects[index])))?;
    candidates.get(nearest).copied()
}
