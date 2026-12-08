//! What the canvas holds: the view, what it has measured, and what the pointer
//! is doing. Each is its own signal, so that a move redraws only what reads it.

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use logic_diagram::canvas::{Handle, HandleId, NodeSize, PanKey, connection, handles_of};
use logic_diagram::geometry::{Point, Rect, Size, Viewport, fit_view};
use logic_diagram::{FlowProjection, Position, document_to_flow};
use platform::ElementRef;

use super::input::Gesture;
use crate::session::Session;

/// The canvas's element, to capture the pointer with and to ask where it is.
#[derive(Clone)]
pub(super) struct Pane {
    pub(super) element: ElementRef,
    pub(super) mounted: Rc<MountedData>,
}

#[derive(Clone, Copy)]
pub(crate) struct CanvasState {
    pub(super) session: Session,
    /// The tables and relations as drawn.
    pub(super) flow: Memo<FlowProjection>,
    pub(super) viewport: Signal<Viewport>,
    pub(super) size: Signal<Size>,
    /// What each table measures, by its id.
    pub(super) sizes: Signal<BTreeMap<String, NodeSize>>,
    /// The table being dragged and where it is: the document is told when the
    /// drag ends.
    pub(super) dragging: Signal<Option<(String, Position)>>,
    /// The connection being dragged: where from, and where its end is.
    pub(super) line: Signal<Option<(HandleId, Point)>>,
    /// The handle a click chose, which a second click connects.
    pub(super) chosen: Signal<Option<HandleId>>,
    pub(super) selected: Signal<Option<String>>,
    pub(super) panning: Signal<bool>,
    /// A zoom that glides.
    pub(super) gliding: Signal<bool>,
    /// The padding of a fit not done yet, for want of a measured table.
    fit: Signal<Option<f64>>,
    pub(super) gesture: CopyValue<Gesture>,
    /// The pointer that pressed: no other moves or ends the gesture.
    pub(super) pointer: CopyValue<i32>,
    pub(super) space: CopyValue<PanKey>,
    pub(super) pane: CopyValue<Option<Pane>>,
    /// The canvas's top left corner in the window.
    pub(super) origin: CopyValue<Point>,
}

pub(crate) fn use_canvas_state(session: Session) -> CanvasState {
    let document = session.document;
    let state = CanvasState {
        session,
        flow: use_memo(move || document_to_flow(&document.read())),
        viewport: use_signal(Viewport::default),
        size: use_signal(Size::default),
        sizes: use_signal(BTreeMap::new),
        dragging: use_signal(|| None),
        line: use_signal(|| None),
        chosen: use_signal(|| None),
        selected: use_signal(|| None),
        panning: use_signal(|| false),
        gliding: use_signal(|| false),
        fit: use_signal(|| Some(logic_diagram::geometry::FIT_PADDING)),
        gesture: use_hook(|| CopyValue::new(Gesture::Idle)),
        pointer: use_hook(|| CopyValue::new(0)),
        space: use_hook(|| CopyValue::new(PanKey::default())),
        pane: use_hook(|| CopyValue::new(None)),
        origin: use_hook(|| CopyValue::new(Point::default())),
    };
    use_effect(move || state.fit_when_measured());
    state
}

impl CanvasState {
    /// Where a table is drawn: the document's place, or the drag's.
    pub(super) fn place(self, id: &str, saved: Position) -> Position {
        match &*self.dragging.read() {
            Some((dragged, at)) if dragged == id => *at,
            _ => saved,
        }
    }

    /// Each table's rectangle, in the order drawn. One not measured yet has no
    /// size.
    pub(super) fn rects(self) -> Vec<Rect> {
        let sizes = self.sizes.read();
        self.flow
            .read()
            .nodes
            .iter()
            .map(|node| {
                let at = self.place(&node.id, node.position);
                let size = sizes.get(&node.id).copied().unwrap_or_default();
                Rect {
                    x: at.x,
                    y: at.y,
                    width: size.width,
                    height: size.height,
                }
            })
            .collect()
    }

    /// Every handle of the diagram, where it is drawn.
    pub(super) fn handles(self) -> Vec<Handle> {
        let sizes = self.sizes.read();
        let (flow, selected) = (self.flow.read(), self.selected.read());
        // In the order drawn: the chosen table is over the others.
        let mut nodes: Vec<_> = flow.nodes.iter().collect();
        nodes.sort_by_key(|node| selected.as_deref() == Some(node.id.as_str()));
        nodes
            .into_iter()
            .filter_map(|node| Some((node, *sizes.get(&node.id)?)))
            .flat_map(|(node, size)| handles_of(node, self.place(&node.id, node.position), size))
            .collect()
    }

    /// Fits every table in the pane, now or once they are measured.
    pub(crate) fn fit(mut self, padding: f64) {
        self.fit.set(Some(padding));
    }

    fn fit_when_measured(mut self) {
        let Some(padding) = (self.fit)() else { return };
        let pane = (self.size)();
        let measured = {
            let sizes = self.sizes.read();
            let drawn = |id: &str| {
                sizes
                    .get(id)
                    .is_some_and(|size| size.width > 0.0 && size.height > 0.0)
            };
            self.flow.read().nodes.iter().all(|node| drawn(&node.id))
        };
        if !measured || pane.width <= 0.0 || pane.height <= 0.0 {
            return;
        }
        if let Some(viewport) = fit_view(&self.rects(), pane, padding) {
            self.viewport.set(viewport);
            self.fit.set(None);
        }
    }

    /// Records one measure of a table.
    pub(super) fn measure(mut self, id: &str, record: impl FnOnce(&mut NodeSize)) {
        let before = self.sizes.peek().get(id).copied().unwrap_or_default();
        let mut after = before;
        record(&mut after);
        if before != after {
            self.sizes.write().insert(id.to_owned(), after);
        }
    }

    /// The relation between two handles, if they can have one.
    pub(super) fn connect(self, from: &HandleId, to: &HandleId) {
        if let Some(relation) = connection(from, to) {
            self.session.edit(|editor| {
                editor.add_relation(relation);
            });
        }
    }

    /// A click on a handle: the first chooses it, the next connects to it.
    pub(super) fn click_handle(mut self, id: HandleId) {
        let from = self.chosen.peek().clone();
        match from {
            Some(from) => {
                self.chosen.set(None);
                self.connect(&from, &id);
            }
            None => self.chosen.set(Some(id)),
        }
    }

    /// The pointer of an event, in the pane's pixels.
    pub(super) fn point(self, client: Point) -> Point {
        let origin = *self.origin.peek();
        Point {
            x: client.x - origin.x,
            y: client.y - origin.y,
        }
    }

    /// Asks the browser where the canvas is now.
    pub(super) fn locate(mut self) {
        let Some(pane) = self.pane.peek().clone() else {
            return;
        };
        spawn(async move {
            if let Ok(rect) = pane.mounted.get_client_rect().await {
                self.origin.set(Point {
                    x: rect.origin.x,
                    y: rect.origin.y,
                });
            }
        });
    }
}
