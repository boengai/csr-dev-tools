//! The pointer over the canvas: it pans, drags a table, drags a connection and
//! drags the `MiniMap`, as ADR-0039 §1 has them.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use logic_diagram::Position;
use logic_diagram::canvas::{
    HandleId, closest_handle, connection, dragged_to, handle_edge, minimap_drag,
    past_drag_threshold,
};
use logic_diagram::geometry::{Point, auto_pan_step};

use super::minimap;
use super::state::CanvasState;

/// What a press landed on.
#[derive(Clone, Debug)]
pub(super) enum Target {
    Pane,
    Node(String),
    Handle(HandleId),
    MiniMap,
}

/// What the pointer is doing.
#[derive(Clone, Debug)]
pub(super) enum Gesture {
    Idle,
    /// Pressed and not moved far enough to drag.
    Press {
        on: Target,
        pointer: i32,
        start: Point,
    },
    Pan {
        last: Point,
    },
    /// `grip` is where on the table, in diagram units, the pointer holds it.
    Node {
        id: String,
        grip: Point,
    },
    Connect {
        from: HandleId,
    },
    MiniMap {
        last: Point,
    },
}

pub(super) fn client(event: &PointerEvent) -> Point {
    let at = event.client_coordinates();
    Point { x: at.x, y: at.y }
}

/// The button a press is made with, if it is one that does anything.
fn button(event: &PointerEvent) -> Option<MouseButton> {
    event
        .trigger_button()
        .filter(|button| matches!(button, MouseButton::Primary | MouseButton::Auxiliary))
}

impl CanvasState {
    fn hold(mut self, event: &PointerEvent, on: Target) {
        self.locate();
        self.gliding.set(false);
        self.pointer.set(event.pointer_id());
        self.gesture.set(Gesture::Press {
            on,
            pointer: event.pointer_id(),
            start: client(event),
        });
    }

    /// A mouse that hovers during a touch drag is another pointer.
    fn pressed_by(self, event: &PointerEvent) -> bool {
        event.pointer_id() == *self.pointer.peek()
    }

    /// A press on the pane, an edge or, with the middle button, a table.
    pub(super) fn press_pane(self, event: &PointerEvent) {
        let modifiers = event.modifiers();
        if event.is_primary() && button(event).is_some() && !modifiers.ctrl() && !modifiers.shift()
        {
            self.hold(event, Target::Pane);
        }
    }

    /// A press with the main button on a table, a handle or the `MiniMap`. Any
    /// other button is left for the pane.
    pub(super) fn press(mut self, event: &PointerEvent, on: Target) {
        // A second finger takes no gesture over.
        if !event.is_primary() || button(event) != Some(MouseButton::Primary) {
            return;
        }
        event.stop_propagation();
        if let Target::Node(id) = &on {
            self.selected.set(Some(id.clone()));
        }
        self.hold(event, on);
    }

    /// A double click on the bare canvas zooms in around it, and out with
    /// Shift.
    pub(super) fn double_clicked(mut self, event: &MouseEvent) {
        let at = event.client_coordinates();
        let around = self.point(Point { x: at.x, y: at.y });
        let factor = if event.modifiers().shift() { 0.5 } else { 2.0 };
        let view = *self.viewport.peek();
        self.gliding.set(true);
        self.viewport.set(view.scale_by(factor, around));
    }

    pub(super) fn moved(mut self, event: &PointerEvent) {
        if !self.pressed_by(event) || matches!(*self.gesture.peek(), Gesture::Idle) {
            return;
        }
        // A release this element never heard of.
        if event.held_buttons().is_empty() {
            self.release(event);
            return;
        }
        let at = client(event);
        let gesture = self.gesture.peek().clone();
        match gesture {
            Gesture::Idle => {}
            Gesture::Press { on, pointer, start } => self.begin(on, pointer, start, at),
            Gesture::Pan { last } => {
                self.pan(at.x - last.x, at.y - last.y);
                self.gesture.set(Gesture::Pan { last: at });
            }
            Gesture::Node { id, grip } => self.drag(&id, grip, at),
            Gesture::Connect { from } => self.draw(&from, at),
            Gesture::MiniMap { last } => self.drag_map(last, at),
        }
    }

    /// The view goes the other way from a drag on the `MiniMap`.
    fn drag_map(mut self, last: Point, at: Point) {
        let scale = minimap::view(&self).view_scale;
        let view = *self.viewport.peek();
        self.viewport
            .set(minimap_drag(view, at.x - last.x, at.y - last.y, scale));
        self.gesture.set(Gesture::MiniMap { last: at });
    }

    pub(super) fn pan(mut self, x: f64, y: f64) {
        let mut viewport = self.viewport.write();
        viewport.x += x;
        viewport.y += y;
    }

    /// A press that has moved far enough becomes a drag, which keeps the
    /// pointer until it ends.
    fn begin(mut self, on: Target, pointer: i32, start: Point, at: Point) {
        let moved = match on {
            Target::Pane | Target::MiniMap => at != start,
            Target::Node(_) | Target::Handle(_) => past_drag_threshold(start, at),
        };
        if !moved {
            return;
        }
        if let Some(pane) = self.pane.peek().as_ref()
            && let Err(error) = platform::pointer::set_pointer_capture(&pane.element, pointer)
        {
            dioxus::logger::tracing::warn!("{error}");
        }
        match on {
            Target::Pane => {
                self.panning.set(true);
                self.pan(at.x - start.x, at.y - start.y);
                self.gesture.set(Gesture::Pan { last: at });
            }
            Target::MiniMap => self.drag_map(start, at),
            Target::Handle(from) => {
                self.chosen.set(None);
                self.gesture.set(Gesture::Connect { from: from.clone() });
                self.draw(&from, at);
            }
            Target::Node(id) => {
                let held = self.viewport.peek().to_flow(self.point(at));
                let place = self
                    .flow
                    .peek()
                    .nodes
                    .iter()
                    .find(|node| node.id == id)
                    .map(|node| node.position);
                // The table keeps the point of it the pointer is on now.
                if let Some(place) = place {
                    let grip = Point {
                        x: held.x - place.x,
                        y: held.y - place.y,
                    };
                    self.gesture.set(Gesture::Node { id, grip });
                }
            }
        }
    }

    /// Near an edge of the canvas the view pans on, one step for each move of
    /// the pointer (ADR-0034 §6: no timer writes a style).
    fn auto_pan(self, at: Point) -> Point {
        let point = self.point(at);
        let (x, y) = auto_pan_step(point, *self.size.peek());
        if x != 0.0 || y != 0.0 {
            self.pan(x, y);
        }
        point
    }

    fn drag(mut self, id: &str, grip: Point, at: Point) {
        let point = self.auto_pan(at);
        let place: Position = dragged_to(*self.viewport.peek(), point, grip);
        self.dragging.set(Some((id.to_owned(), place)));
    }

    /// The connection's line ends on the pointer, or on the handle it is by if
    /// the two can be connected.
    fn draw(mut self, from: &HandleId, at: Point) {
        let point = self.auto_pan(at);
        let pointer = self.viewport.peek().to_flow(point);
        let handles = self.handles();
        let end = closest_handle(pointer, &handles, from)
            .filter(|handle| connection(from, &handle.id).is_some())
            .map_or(pointer, |handle| handle_edge(handle.center, handle.id.kind));
        self.line.set(Some((from.clone(), end)));
    }

    /// The browser took the pointer away: nothing was dropped and nothing
    /// clicked, so no connection is made and the choice stays. A table or a
    /// view dragged so far stays where it is, as `main`'s drag ends on
    /// `touchcancel`.
    pub(super) fn cancel(mut self, event: &PointerEvent) {
        let dropped = matches!(
            *self.gesture.peek(),
            Gesture::Connect { .. } | Gesture::Press { .. }
        );
        if self.pressed_by(event) && dropped {
            self.gesture.set(Gesture::Idle);
            self.line.set(None);
        }
        self.release(event);
    }

    pub(super) fn release(mut self, event: &PointerEvent) {
        if !self.pressed_by(event) {
            return;
        }
        let gesture = std::mem::replace(&mut *self.gesture.write(), Gesture::Idle);
        match gesture {
            // A click on the bare canvas lets go of what was chosen.
            Gesture::Press {
                on: Target::Pane, ..
            } => {
                self.selected.set(None);
                self.chosen.set(None);
            }
            Gesture::Pan { .. } => self.panning.set(false),
            Gesture::Node { id, .. } => {
                let place = self.dragging.peek().as_ref().map(|(_, place)| *place);
                if let Some(place) = place {
                    self.session.edit(|editor| editor.move_table(&id, place));
                }
                self.dragging.set(None);
            }
            Gesture::Connect { from } => {
                let pointer = self.viewport.peek().to_flow(self.point(client(event)));
                let handles = self.handles();
                if let Some(to) = closest_handle(pointer, &handles, &from) {
                    self.connect(&from, &to.id);
                }
                self.line.set(None);
            }
            Gesture::Idle | Gesture::Press { .. } | Gesture::MiniMap { .. } => {}
        }
    }
}
