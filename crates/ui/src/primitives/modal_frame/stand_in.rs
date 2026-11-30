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
    trigger: Rc<RefCell<Option<Callback<()>>>>,
    frame: Rc<RefCell<Option<Callback<Event>>>>,
}

impl StandInBrowser {
    /// The one trigger a test's tile renders.
    pub(crate) fn render_trigger(&self, trigger: Callback<()>) {
        self.trigger.replace(Some(trigger));
    }

    /// The one modal frame a test renders.
    pub(super) fn render_frame(&self, frame: Callback<Event>) {
        self.frame.replace(Some(frame));
    }

    pub(crate) fn press_trigger(&self, dom: &VirtualDom) {
        let trigger = *self.trigger.borrow();
        dom.in_runtime(|| trigger.expect("no trigger is rendered").call(()));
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
