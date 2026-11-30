//! For host tests, what only a browser does. There no `<dialog>` mounts,
//! `platform` can show none and times no exit, and no event is dispatched. A
//! test with a [`StandInBrowser`] in its root context says what the browser
//! would have: a tile's trigger was pressed, the dialog mounted, the user
//! dismissed it, the exit ended.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use super::lifecycle::Event;

#[derive(Clone, Default)]
pub(crate) struct StandInBrowser {
    tile: Rc<RefCell<Option<Callback<usize>>>>,
    frame: Rc<RefCell<Option<Callback<Event>>>>,
}

impl StandInBrowser {
    /// The one tile a test renders, told which trigger was pressed.
    pub(crate) fn render_tile(&self, press: Callback<usize>) {
        self.tile.replace(Some(press));
    }

    /// The one modal frame a test renders.
    pub(super) fn render_frame(&self, frame: Callback<Event>) {
        self.frame.replace(Some(frame));
    }

    pub(crate) fn press_first_trigger(&self, dom: &VirtualDom) {
        let press = *self.tile.borrow();
        dom.in_runtime(|| press.expect("no tile is rendered").call(0));
    }

    pub(crate) fn dialog_mounted(&self, dom: &VirtualDom) {
        self.tell(dom, Event::Mounted);
    }

    /// Escape, the close dot or the backdrop.
    pub(crate) fn user_dismisses(&self, dom: &VirtualDom) {
        self.tell(dom, Event::UserAsked);
    }

    /// The exit's `transitionend`, or its timeout.
    pub(crate) fn exit_ends(&self, dom: &VirtualDom) {
        self.tell(dom, Event::ExitFinished);
    }

    fn tell(&self, dom: &VirtualDom, event: Event) {
        let frame = *self.frame.borrow();
        dom.in_runtime(|| frame.expect("no modal frame is rendered").call(event));
    }
}
