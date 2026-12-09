//! A drag to the right on a toast dismisses it, as `main`'s Radix toast does
//! (#394). `Swipe` is the gesture alone, with no browser in it: what a pointer
//! did goes in, and whether to take hold of the pointer, dismiss the toast or
//! let it be comes out. `Drag` is its view: it reads the events.
//!
//! Radix's numbers and rules, read from `@radix-ui/react-toast` 1.2.24 (the
//! version `main` pins), whose defaults no call site changes:
//!
//! - the direction is `right`, and a drag's length is how far right of where
//!   the pointer went down it is, never less than nothing;
//! - the swipe starts once that length is over 2 px for a mouse or a pen, or
//!   10 px for a finger. A press that goes the wrong way first, more than that
//!   left or up or down, with no rightward length over it, is no swipe, however
//!   the pointer then moves;
//! - the toast holds the pointer from the press, so the drag goes on outside the
//!   toast and the window, and its release is always heard. Radix takes hold
//!   when the swipe starts, so a press that left the toast before that, and went
//!   up elsewhere, leaves a gesture on that a later drag over the toast would
//!   go on with;
//! - on release, a drag of more than 50 px dismisses the toast, and anything
//!   less, such as one dragged back, leaves it. Nothing follows the finger on
//!   `main` (no style reads Radix's `data-swipe` attributes or its
//!   `--radix-toast-swipe-*` properties), so there is nothing to snap back.

use dioxus::events::MountedEvent;
use dioxus::html::input_data::MouseButton;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::{ElementRef, pointer};

use super::BOARD;
use super::board::ToastId;

/// How far right a drag must go to dismiss the toast, as Radix's default.
const THRESHOLD: f64 = 50.0;
/// How far a mouse or a pen goes before it is a swipe, or before the toast is
/// sure it is not one.
const POINTER_BUFFER: f64 = 2.0;
/// The same for a finger, which is less steady.
const TOUCH_BUFFER: f64 = 10.0;

/// What is touching the toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Device {
    /// A mouse or a pen.
    Pointer,
    Touch,
}

impl Device {
    fn buffer(self) -> f64 {
        match self {
            Self::Pointer => POINTER_BUFFER,
            Self::Touch => TOUCH_BUFFER,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    #[default]
    Idle,
    /// Down, not yet taken for a swipe or for something else.
    Pressed { pointer: i32, from: (f64, f64) },
    /// A swipe, `length` px to the right at the last move.
    Swiping {
        pointer: i32,
        from: (f64, f64),
        length: f64,
    },
}

/// What a move came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moved {
    Nothing,
    /// It is a swipe now.
    Started,
    /// It is no swipe, and will not be one: the toast lets go of the pointer.
    Rejected,
}

/// What a release came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Released {
    /// There was no swipe, or the drag was too short.
    Left,
    /// The drag was long enough.
    Dismiss,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Swipe {
    state: State,
}

impl Swipe {
    /// A pointer went down on the toast: its main button, or a finger or a
    /// pen, and the first of them. A swipe that has started stays with its
    /// pointer: another one going down, a mouse over a finger, does not take
    /// it. A press that has not become a swipe is given up for the new one.
    pub(super) fn press(&mut self, pointer: i32, at: (f64, f64)) {
        if matches!(self.state, State::Swiping { pointer: id, .. } if id != pointer) {
            return;
        }
        self.state = State::Pressed { pointer, from: at };
    }

    /// The pointer moved. `held` is whether it is still down: a move with
    /// nothing held is a pointer that went up where the toast did not hear it,
    /// and no part of a drag.
    pub(super) fn moved(
        &mut self,
        pointer: i32,
        at: (f64, f64),
        device: Device,
        held: bool,
    ) -> Moved {
        let (id, from) = match self.state {
            State::Idle => return Moved::Nothing,
            State::Pressed { pointer, from } | State::Swiping { pointer, from, .. } => {
                (pointer, from)
            }
        };
        if id != pointer {
            return Moved::Nothing;
        }
        if !held {
            self.state = State::Idle;
            return Moved::Rejected;
        }
        let (x, y) = (at.0 - from.0, at.1 - from.1);
        let length = x.max(0.0);
        let buffer = device.buffer();
        match self.state {
            State::Swiping { .. } => {
                self.state = State::Swiping {
                    pointer,
                    from,
                    length,
                };
                Moved::Nothing
            }
            _ if length > buffer => {
                self.state = State::Swiping {
                    pointer,
                    from,
                    length,
                };
                Moved::Started
            }
            _ => {
                // Radix gives up on a press that went another way first.
                if x.abs() > buffer || y.abs() > buffer {
                    self.state = State::Idle;
                    return Moved::Rejected;
                }
                Moved::Nothing
            }
        }
    }

    /// The pointer went up.
    pub(super) fn released(&mut self, pointer: i32) -> Released {
        match self.state {
            State::Pressed { pointer: id, .. } if id == pointer => {
                self.state = State::Idle;
                Released::Left
            }
            State::Swiping {
                pointer: id,
                length,
                ..
            } if id == pointer => {
                self.state = State::Idle;
                if length > THRESHOLD {
                    Released::Dismiss
                } else {
                    Released::Left
                }
            }
            _ => Released::Left,
        }
    }

    /// The system took the pointer back (`pointercancel`). Radix hears
    /// nothing of it and keeps the gesture, so the next move would go on with
    /// it: here it ends.
    pub(super) fn cancelled(&mut self, pointer: i32) {
        let (State::Pressed { pointer: id, .. } | State::Swiping { pointer: id, .. }) = self.state
        else {
            return;
        };
        if id == pointer {
            self.state = State::Idle;
        }
    }
}

/// One toast's swipe, with what it needs to read the events and to act.
#[derive(Clone, Copy)]
pub(super) struct Drag {
    id: ToastId,
    swipe: Signal<Swipe>,
    node: Signal<Option<ElementRef>>,
}

impl Drag {
    pub(super) fn new(id: ToastId) -> Self {
        Self {
            id,
            swipe: use_signal(Swipe::default),
            node: use_signal(|| None),
        }
    }

    pub(super) fn mounted(mut self, event: &MountedEvent) {
        self.node.set(ElementRef::from_mounted(event).ok());
    }

    pub(super) fn pressed(mut self, event: &PointerEvent) {
        // As Radix: only the main button, and here only the first finger, so a
        // second one does not take the drag from the first.
        if event.trigger_button() != Some(MouseButton::Primary) || !event.is_primary() {
            return;
        }
        let point = event.client_coordinates();
        self.swipe
            .write()
            .press(event.pointer_id(), (point.x, point.y));
        if let Some(node) = self.node.peek().as_ref()
            && let Err(error) = pointer::set_pointer_capture(node, event.pointer_id())
        {
            warn!("a toast could not capture the pointer: {error}");
        }
    }

    pub(super) fn moved(mut self, event: &PointerEvent) {
        let point = event.client_coordinates();
        let device = if event.pointer_type() == "touch" {
            Device::Touch
        } else {
            Device::Pointer
        };
        let held = event.held_buttons().contains(MouseButton::Primary);
        let moved = self
            .swipe
            .write()
            .moved(event.pointer_id(), (point.x, point.y), device, held);
        // A press that is no swipe is not held on to, so that the pointer leaving
        // the list resumes the toasts, as on `main`, where it never was.
        if moved == Moved::Rejected
            && let Some(node) = self.node.peek().as_ref()
            && let Err(error) = pointer::release_pointer_capture(node, event.pointer_id())
        {
            warn!("a toast could not let go of the pointer: {error}");
        }
    }

    pub(super) fn released(mut self, event: &PointerEvent) {
        if self.swipe.write().released(event.pointer_id()) == Released::Dismiss {
            BOARD.write().dismiss(self.id);
        }
    }

    pub(super) fn cancelled(mut self, event: &PointerEvent) {
        self.swipe.write().cancelled(event.pointer_id());
    }
}

#[cfg(test)]
mod tests;
