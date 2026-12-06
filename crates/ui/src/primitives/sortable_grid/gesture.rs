//! What a person has done to the grid since they pressed a card or a key: the
//! order of the events, and what each one comes to. Pure, so the order of
//! events is tested without a browser: a press learns where the cards are only
//! after reading them, and a release or a key can come first.

use super::drag::{Drag, Mode};
use super::layout::{Arrow, Rect};

/// How far a pressed pointer must move before the card is picked up, in
/// pixels (`PointerSensor`'s `activationConstraint.distance`).
const ACTIVATION_DISTANCE: f64 = 5.0;

/// What an event did, for the grid to tell the owner and to announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Nothing,
    /// The card at this index was picked up.
    Picked(usize),
    /// The card at `active` is now over the card at `over`.
    Over {
        active: usize,
        over: usize,
    },
    /// The card at `from` was dropped over the card at `to`.
    Dropped {
        from: usize,
        to: usize,
    },
    /// The drag of the card at this index was given up.
    Cancelled(usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
enum State {
    #[default]
    Idle,
    /// A pointer is down on a card and has not moved far enough to pick it up.
    Pressing {
        pointer: i32,
        at: (f64, f64),
        active: usize,
        ids: Vec<String>,
        rects: Option<Vec<Rect>>,
    },
    Dragging(Drag),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Gesture {
    /// Counts the presses and key starts: a read of the cards' places that
    /// finishes late is told from a newer gesture by it.
    serial: u64,
    state: State,
}

impl Gesture {
    pub(super) fn drag(&self) -> Option<&Drag> {
        match &self.state {
            State::Dragging(drag) => Some(drag),
            _ => None,
        }
    }

    /// The ids of the cards, in order, as the gesture that is on saw them: a
    /// press or a drag. `None` when nothing is on.
    pub(super) fn ids(&self) -> Option<&[String]> {
        match &self.state {
            State::Pressing { ids, .. } => Some(ids),
            State::Dragging(drag) => Some(&drag.ids),
            State::Idle => None,
        }
    }

    fn is_pointer_gesture_of(&self, pointer: i32) -> bool {
        match &self.state {
            State::Pressing {
                pointer: pressed, ..
            } => *pressed == pointer,
            State::Dragging(drag) => drag.is_dragged_by(pointer),
            State::Idle => false,
        }
    }

    pub(super) fn is_idle(&self) -> bool {
        self.state == State::Idle
    }

    pub(super) fn mode(&self) -> Option<Mode> {
        self.drag().map(|drag| drag.mode)
    }

    /// A pointer went down on the card at `active`. The number it returns names
    /// this press to [`Gesture::measured`]. A drag that the keyboard had going
    /// is given up. Another pointer pressing in the middle of a pointer drag
    /// changes nothing, and gets `None`.
    pub(super) fn press(
        &mut self,
        pointer: i32,
        at: (f64, f64),
        active: usize,
        ids: Vec<String>,
    ) -> Option<(u64, Outcome)> {
        let outcome = match self.mode() {
            Some(Mode::Pointer) => return None,
            Some(Mode::Keyboard) => self.cancel(),
            None => Outcome::Nothing,
        };
        self.serial += 1;
        self.state = State::Pressing {
            pointer,
            at,
            active,
            ids,
            rects: None,
        };
        Some((self.serial, outcome))
    }

    /// The cards' places are read, for the press numbered `serial`.
    pub(super) fn measured(&mut self, serial: u64, places: Vec<Rect>) {
        if serial != self.serial {
            return;
        }
        if let State::Pressing { rects, .. } = &mut self.state {
            *rects = Some(places);
        }
    }

    /// A pointer moved. `down` is whether its main button is still down: a
    /// pointer that moves with it up is the one whose release was never seen,
    /// and gives up its gesture; another pointer's hover changes nothing.
    pub(super) fn moved(&mut self, pointer: i32, at: (f64, f64), down: bool) -> Outcome {
        if !down {
            return if self.is_pointer_gesture_of(pointer) {
                self.cancel()
            } else {
                Outcome::Nothing
            };
        }
        match std::mem::take(&mut self.state) {
            State::Pressing {
                pointer: pressed,
                at: from,
                active,
                ids,
                rects: Some(rects),
            } if pressed == pointer
                && (at.0 - from.0).hypot(at.1 - from.1) > ACTIVATION_DISTANCE =>
            {
                let drag = Drag::by_pointer(pointer, ids, rects, active, from, at);
                self.state = State::Dragging(drag);
                Outcome::Picked(active)
            }
            State::Dragging(mut drag) if drag.is_dragged_by(pointer) => {
                let outcome = if drag.pointer_to(at) {
                    Outcome::Over {
                        active: drag.active,
                        over: drag.over,
                    }
                } else {
                    Outcome::Nothing
                };
                self.state = State::Dragging(drag);
                outcome
            }
            other => {
                self.state = other;
                Outcome::Nothing
            }
        }
    }

    /// The pointer was released: a drag ends, and a press that never moved far
    /// is a click, which the card has no use for.
    pub(super) fn released(&mut self, pointer: i32) -> Outcome {
        match &self.state {
            State::Pressing {
                pointer: pressed, ..
            } if *pressed == pointer => {
                self.state = State::Idle;
                Outcome::Nothing
            }
            State::Dragging(drag) if drag.is_dragged_by(pointer) => self.drop_card(),
            _ => Outcome::Nothing,
        }
    }

    /// A key that starts a drag was pressed. The number names this start to
    /// [`Gesture::keyed`]. `None` while anything is on.
    pub(super) fn begin_key(&mut self) -> Option<u64> {
        if self.state != State::Idle {
            return None;
        }
        self.serial += 1;
        Some(self.serial)
    }

    /// A key start that is still reading the cards' places is not to pick
    /// anything up: the handle it was for has lost focus.
    pub(super) fn forget_pending_key(&mut self) {
        if self.state == State::Idle {
            self.serial += 1;
        }
    }

    /// The cards' places are read, for the key start numbered `serial`: the card
    /// at `active` is picked up, unless something else has begun since.
    pub(super) fn keyed(
        &mut self,
        serial: u64,
        ids: Vec<String>,
        rects: Vec<Rect>,
        active: usize,
    ) -> Outcome {
        if serial != self.serial || self.state != State::Idle {
            return Outcome::Nothing;
        }
        self.state = State::Dragging(Drag::by_keyboard(ids, rects, active));
        Outcome::Picked(active)
    }

    /// An arrow key while the keyboard has a card.
    pub(super) fn arrow(&mut self, key: Arrow) -> Outcome {
        match &mut self.state {
            State::Dragging(drag) if drag.mode == Mode::Keyboard => {
                if drag.key_to(key) {
                    Outcome::Over {
                        active: drag.active,
                        over: drag.over,
                    }
                } else {
                    Outcome::Nothing
                }
            }
            _ => Outcome::Nothing,
        }
    }

    /// The card is let go where it is over.
    pub(super) fn drop_card(&mut self) -> Outcome {
        match std::mem::take(&mut self.state) {
            State::Dragging(drag) => Outcome::Dropped {
                from: drag.active,
                to: drag.over,
            },
            other => {
                self.state = other;
                Outcome::Nothing
            }
        }
    }

    /// The drag is given up, and the card stays where it was. A press still on
    /// is dropped too, so that moving on picks nothing up.
    pub(super) fn cancel(&mut self) -> Outcome {
        match std::mem::take(&mut self.state) {
            State::Dragging(drag) => Outcome::Cancelled(drag.active),
            _ => Outcome::Nothing,
        }
    }
}
