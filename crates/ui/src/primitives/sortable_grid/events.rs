//! What a pointer and a key do on a card's handle. Each only reads the event,
//! and hands the gesture what it learned: `gesture.rs` decides what came of it.

use dioxus::html::input_data::MouseButton;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::{ElementRef, pointer};

use super::drag::Mode;
use super::grid::Grid;
use super::layout::Arrow;

/// What a key on a handle asks for. The logical key is read, not the physical
/// one, so that the keypad's Enter and arrows work as the main ones do.
enum Pressed {
    Pick,
    Tab,
    Escape,
    Arrow(Arrow),
    Other,
}

fn pressed(event: &KeyboardEvent) -> Pressed {
    match event.key() {
        Key::Enter => Pressed::Pick,
        Key::Character(text) if text == " " => Pressed::Pick,
        Key::Tab => Pressed::Tab,
        Key::Escape => Pressed::Escape,
        Key::ArrowLeft => Pressed::Arrow(Arrow::Left),
        Key::ArrowRight => Pressed::Arrow(Arrow::Right),
        Key::ArrowUp => Pressed::Arrow(Arrow::Up),
        Key::ArrowDown => Pressed::Arrow(Arrow::Down),
        _ => Pressed::Other,
    }
}

impl Grid {
    /// The main button, a finger or a pen went down on the handle of card `id`.
    /// The grid takes the pointer, so that the drag goes on outside the handle
    /// and the window, and the release is seen.
    pub(super) fn press(self, id: &str, event: &PointerEvent, handle: Option<&ElementRef>) {
        // Only the main button and a primary pointer grab: a right click opens
        // the browser's menu, and a second finger does not take a drag.
        if event.trigger_button() != Some(MouseButton::Primary) || !event.is_primary() {
            return;
        }
        let Some(index) = self.index_of(id) else {
            return;
        };
        let point = event.client_coordinates();
        let pointer_id = event.pointer_id();
        let mut gesture = self.gesture;
        let Some((serial, outcome)) =
            gesture
                .write()
                .press(pointer_id, (point.x, point.y), index, self.ids())
        else {
            return;
        };
        self.settle(outcome);
        if let Some(handle) = handle
            && let Err(error) = pointer::set_pointer_capture(handle, pointer_id)
        {
            warn!("the sortable grid could not capture the pointer: {error}");
        }
        let ids = self.ids();
        spawn(async move {
            // The owner may have changed its cards while they were read.
            if let Some(rects) = self.measure().await
                && self.same_cards(&ids)
            {
                gesture.write().measured(serial, rects);
            }
        });
    }

    pub(super) fn moved(self, event: &PointerEvent) {
        if self.gesture.peek().is_idle() || !self.fresh() {
            return;
        }
        let point = event.client_coordinates();
        let mut gesture = self.gesture;
        let down = event.held_buttons().contains(MouseButton::Primary);
        let outcome = gesture
            .write()
            .moved(event.pointer_id(), (point.x, point.y), down);
        self.settle(outcome);
    }

    /// The pointer was released, or the system took it back (`pointercancel`).
    pub(super) fn released(self, event: &PointerEvent, cancelled: bool) {
        if self.gesture.peek().is_idle() || !self.fresh() {
            return;
        }
        let mut gesture = self.gesture;
        let outcome = if cancelled {
            gesture.write().cancel()
        } else {
            gesture.write().released(event.pointer_id())
        };
        self.settle(outcome);
    }

    /// A key on the handle of card `id`. Space and Enter pick it up; then the
    /// arrows move it, Space, Enter and Tab drop it, and Escape gives it up.
    pub(super) fn key(self, id: &str, event: &KeyboardEvent) {
        if !self.fresh() {
            return;
        }
        let mode = self.gesture.peek().mode();
        let mut gesture = self.gesture;
        let held_down = event.is_auto_repeating();
        match (mode, pressed(event)) {
            // A key held down repeats: the pick up must not be taken for a drop,
            // nor the drop for another pick up. Arrows go on moving as they repeat.
            (_, Pressed::Pick | Pressed::Tab) if held_down => event.prevent_default(),
            (None, Pressed::Pick) => {
                event.prevent_default();
                self.pick_up(id);
            }
            (Some(Mode::Keyboard), Pressed::Pick | Pressed::Tab) => {
                event.prevent_default();
                let outcome = gesture.write().drop_card();
                self.settle(outcome);
            }
            (Some(Mode::Keyboard), Pressed::Arrow(key)) => {
                event.prevent_default();
                let outcome = gesture.write().arrow(key);
                self.settle(outcome);
            }
            (Some(_), Pressed::Escape) => self.escape(event),
            _ => {}
        }
    }

    /// Escape gives a drag up wherever focus is in the grid: a Tab during a
    /// pointer drag may have moved it off the handle, to a card's remove badge.
    pub(super) fn escape(self, event: &KeyboardEvent) {
        if self.gesture.peek().is_idle() || !matches!(pressed(event), Pressed::Escape) {
            return;
        }
        // The dialog around the grid would close on this key: it is the drag's.
        event.prevent_default();
        event.stop_propagation();
        let mut gesture = self.gesture;
        let outcome = gesture.write().cancel();
        self.settle(outcome);
    }

    fn pick_up(self, id: &str) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let mut gesture = self.gesture;
        let Some(serial) = gesture.write().begin_key() else {
            return;
        };
        let ids = self.ids();
        spawn(async move {
            if let Some(rects) = self.measure().await
                && self.same_cards(&ids)
            {
                let outcome = gesture.write().keyed(serial, ids, rects, index);
                self.settle(outcome);
            }
        });
    }

    /// The handle lost focus: a card the keyboard holds is let go where it was,
    /// since the keys that move it go to the focused element.
    pub(super) fn blurred(self) {
        let mut gesture = self.gesture;
        if self.gesture.peek().mode() != Some(Mode::Keyboard) {
            // A pick up that is still reading the cards' places is given up too.
            gesture.write().forget_pending_key();
            return;
        }
        let outcome = gesture.write().cancel();
        self.settle(outcome);
    }
}
