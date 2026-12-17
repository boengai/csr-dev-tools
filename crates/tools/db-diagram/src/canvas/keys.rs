//! The wheel over the canvas, and the Space key that makes it pan.

use std::rc::Rc;

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;
use logic_diagram::canvas::{DeltaMode, PressedIn, Wheel, WheelEffect, wheel_effect, zoom_factor};
use logic_diagram::geometry::Point;
use platform::events::{
    KeyDown, KeyTarget, KeyUp, Listener, on_document_key_down, on_document_key_up, on_window_blur,
    on_window_context_menu,
};

use super::state::CanvasState;

fn wheel(event: &WheelEvent) -> Wheel {
    let (mode, delta) = match event.delta() {
        WheelDelta::Pixels(by) => (DeltaMode::Pixel, (by.x, by.y)),
        WheelDelta::Lines(by) => (DeltaMode::Line, (by.x, by.y)),
        WheelDelta::Pages(by) => (DeltaMode::Page, (by.x, by.y)),
    };
    let modifiers = event.modifiers();
    Wheel {
        x: delta.0,
        y: delta.1,
        mode,
        ctrl: modifiers.ctrl(),
        meta: modifiers.meta(),
        shift: modifiers.shift(),
    }
}

fn mac() -> bool {
    platform::navigator::user_agent().is_ok_and(|agent| agent.contains("Mac"))
}

impl CanvasState {
    /// The wheel zooms around the pointer, or pans while Space is held. It
    /// never scrolls or zooms the page.
    pub(super) fn wheeled(mut self, event: &WheelEvent) {
        event.prevent_default();
        self.locate();
        self.gliding.set(false);
        let at = event.client_coordinates();
        let around = self.point(Point { x: at.x, y: at.y });
        let held = self.space.peek().held();
        match wheel_effect(wheel(event), held, mac()) {
            WheelEffect::Zoom(factor) => {
                let view = *self.viewport.peek();
                self.viewport.set(view.scale_by(factor, around));
            }
            WheelEffect::Pan { x, y } => self.pan(x, y),
        }
    }

    /// The wheel over the `MiniMap` zooms around the middle of the canvas.
    pub(super) fn wheeled_over_map(mut self, event: &WheelEvent) {
        event.prevent_default();
        event.stop_propagation();
        let size = *self.size.peek();
        let middle = Point {
            x: size.width / 2.0,
            y: size.height / 2.0,
        };
        let view = *self.viewport.peek();
        self.viewport
            .set(view.scale_by(zoom_factor(wheel(event), mac()), middle));
    }
}

fn pressed_in(target: KeyTarget) -> PressedIn {
    match target {
        KeyTarget::TextEntry => PressedIn::Typing,
        KeyTarget::Control => PressedIn::Control,
        KeyTarget::Other => PressedIn::Elsewhere,
    }
}

/// Follows the Space key over the whole page while the canvas is there.
pub(super) fn use_space_key(state: &CanvasState) {
    let mut space = state.space;
    let down = use_callback(
        move |(code, key, modified, target): (String, String, bool, PressedIn)| {
            space.write().down(&code, &key, modified, target)
        },
    );
    let up = use_callback(move |(code, key): (String, String)| space.write().up(&code, &key));
    let lost = use_callback(move |()| space.write().reset());
    use_hook(move || {
        let listeners: [Option<Listener>; 4] = [
            on_document_key_down(move |key: &KeyDown| {
                let pressed = (
                    key.code().to_owned(),
                    key.key().to_owned(),
                    key.modified(),
                    pressed_in(key.target()),
                );
                if down.call(pressed) {
                    key.prevent_default();
                }
            })
            .ok(),
            on_document_key_up(move |key: &KeyUp| {
                up.call((key.code().to_owned(), key.key().to_owned()));
            })
            .ok(),
            on_window_blur(move || lost.call(())).ok(),
            on_window_context_menu(move || lost.call(())).ok(),
        ];
        Rc::new(listeners)
    });
}
