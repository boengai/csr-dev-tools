//! Which pointer a gesture belongs to, from its press to its release. Pure, so
//! that the order of events is tested without a browser: the press knows the
//! pointer at once, but the drag begins only once the image's place is read,
//! and the release can come first.

use super::geometry::Drag;

/// A drag that has begun: which pointer, how, and where the image is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Active {
    pub(super) pointer: i32,
    pub(super) drag: Drag,
    pub(super) origin: (f64, f64),
}

/// What became of a drag that was waiting for the image's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Begin {
    Begun,
    /// The pointer was released first: the press and the release are a click.
    Released,
    /// Another pointer pressed first: this drag is stale.
    Replaced,
}

/// What a release of a pointer did to the gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Release {
    /// Not the pointer of the gesture, or no gesture.
    Ignored,
    /// The drag was on: the crop is final.
    Ended,
    /// The drag had not begun: it never will, and the press that is waiting for
    /// the image's place finishes the gesture itself.
    BeforeBegin,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Gesture {
    /// Counts the presses: a press that reads the image's place late is told
    /// from a newer one by it, whatever the pointer's id (a mouse's is always
    /// the same).
    presses: u64,
    pressed: Option<i32>,
    active: Option<Active>,
}

impl Gesture {
    /// A pointer went down: the gesture is its, and a drag still on is dropped.
    /// The number it returns names this press to [`Gesture::begin`].
    pub(super) fn press(&mut self, pointer: i32) -> u64 {
        self.presses += 1;
        self.pressed = Some(pointer);
        self.active = None;
        self.presses
    }

    /// The image's place is known, for the press numbered `press`. Not `Begun`
    /// when the pointer was released, or another press came, meanwhile: the drag
    /// must not begin.
    pub(super) fn begin(&mut self, press: u64, active: Active) -> Begin {
        if press != self.presses {
            return Begin::Replaced;
        }
        if self.pressed.is_none() {
            return Begin::Released;
        }
        self.active = Some(active);
        Begin::Begun
    }

    /// The drag of `pointer`, when it is the gesture's.
    pub(super) fn of(&self, pointer: i32) -> Option<Active> {
        self.active.filter(|active| active.pointer == pointer)
    }

    pub(super) fn release(&mut self, pointer: i32) -> Release {
        if self.pressed != Some(pointer) {
            return Release::Ignored;
        }
        self.pressed = None;
        if self.active.take().is_some() {
            Release::Ended
        } else {
            Release::BeforeBegin
        }
    }

    /// Whether the crop being drawn is a new one, with no handle to draw.
    pub(super) fn drawing(&self) -> bool {
        self.active
            .is_some_and(|active| active.drag.resize && active.drag.ord.is_none())
    }
}
