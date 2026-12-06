//! What the select's list and the dropdown menu share: a popup in the top
//! layer, under the element that opened it (ADR-0034 §4 and §7). The elements
//! it is drawn on, which side of the trigger it opened on, and whether it is
//! up yet.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::popup::{self, Shown, Side};

/// Handles on a popup. `Copy`, so the owner's state holds one.
#[derive(Clone, Copy)]
pub(in crate::primitives) struct Popup {
    /// The element that opens it, which it is placed under.
    pub(in crate::primitives) trigger: Signal<Option<ElementRef>>,
    /// The `popover="manual"` layer the list sits on.
    pub(in crate::primitives) layer: Signal<Option<ElementRef>>,
    /// The list, which is placed.
    pub(in crate::primitives) list: Signal<Option<ElementRef>>,
    side: Signal<Side>,
    /// Set once the list is in the top layer and placed: only then can an
    /// item of it take focus.
    pub(in crate::primitives) shown: Signal<bool>,
}

pub(in crate::primitives) fn use_popup() -> Popup {
    Popup {
        trigger: use_signal(|| None),
        layer: use_signal(|| None),
        list: use_signal(|| None),
        side: use_signal(|| Side::Bottom),
        shown: use_signal(|| false),
    }
}

/// What [`Popup::put_up`] came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::primitives) enum Put {
    /// The layer, the list or the trigger is not drawn yet: the effect runs
    /// again when it is.
    NotYet,
    Up,
    /// The browser would not show it. The owner must not go on saying it is
    /// open.
    Failed,
}

impl Popup {
    /// Puts the layer in the top layer and the list under the trigger. `what`
    /// names the popup in the log.
    pub(in crate::primitives) fn put_up(mut self, what: &str) -> Put {
        let (Some(layer), Some(list)) = ((self.layer)(), (self.list)()) else {
            return Put::NotYet;
        };
        let Some(anchor) = self.trigger.peek().clone() else {
            return Put::NotYet;
        };
        match popup::show(&layer) {
            Ok(Shown::TopLayer) => match popup::place_under(&list, &anchor) {
                Ok(placed) => self.side.set(placed),
                Err(error) => warn!("the {what} cannot be placed: {error}"),
            },
            // No `popover` in this browser: the list stays where its CSS puts it.
            Ok(Shown::InPlace) => {}
            Err(error) => {
                warn!("the {what} cannot be shown in the top layer: {error}");
                return Put::Failed;
            }
        }
        self.shown.set(true);
        Put::Up
    }

    /// The popup is gone: its elements are forgotten. The trigger stays.
    pub(in crate::primitives) fn take_down(mut self) {
        self.shown.set(false);
        self.layer.set(None);
        self.list.set(None);
    }

    /// Which side of the trigger it opened on, for a `data-side` attribute.
    pub(in crate::primitives) fn data_side(self) -> &'static str {
        match (self.side)() {
            Side::Bottom => "bottom",
            Side::Top => "top",
        }
    }
}
