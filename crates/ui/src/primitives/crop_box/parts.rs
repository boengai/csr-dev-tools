//! What the crop box draws over the image: the dim, the crop, and its handles.

use dioxus::prelude::*;

use super::geometry::{Crop, Grab, Handle};
use super::session::{Config, Session};

/// The part of the image outside the crop, dimmed. The crop is a hole in it: a
/// box whose shadow covers everything around it, held inside the image.
pub(super) fn mask(crop: Crop) -> Element {
    rsx! {
        div { class: "pointer-events-none absolute inset-0 overflow-hidden",
            div {
                class: "absolute shadow-[0_0_0_9999px_#00000080]",
                top: "{crop.y}px",
                left: "{crop.x}px",
                width: "{crop.width}px",
                height: "{crop.height}px",
            }
        }
    }
}

/// The crop, with the handles and bars that resize it. A fixed aspect has only
/// the corners, and so does a new crop being drawn.
pub(super) fn selection(crop: Crop, session: Session, config: Config) -> Element {
    let drawing = session.drawing();
    let only_corners = config.aspect.is_some();
    rsx! {
        div {
            class: "absolute cursor-move outline-1 outline-white outline-dashed focus:outline-2 focus:outline-sky-500 focus:outline-solid",
            role: "group",
            tabindex: "0",
            "aria-label": "Use the arrow keys to move the crop selection area",
            top: "{crop.y}px",
            left: "{crop.x}px",
            width: "{crop.width}px",
            height: "{crop.height}px",
            onpointerdown: move |event| {
                event.stop_propagation();
                session.press(&event, config, Grab::Move);
            },
            onkeydown: move |event| session.key(&event, config, None),
            if !drawing {
                // The bars first, so that a handle on a corner is above them.
                if !only_corners {
                    for ord in [Handle::N, Handle::E, Handle::S, Handle::W] {
                        {bar(ord, session, config)}
                    }
                }
                for ord in Handle::ALL.into_iter().filter(|ord| ord.is_corner() || !only_corners) {
                    {handle(ord, session, config)}
                }
            }
        }
    }
}

/// A square on a corner or side, which the keys move and a pointer drags.
fn handle(ord: Handle, session: Session, config: Config) -> Element {
    let (place, label) = ord.handle();
    let sides = if ord.is_corner() {
        ""
    } else {
        "pointer-coarse:hidden"
    };
    rsx! {
        div {
            key: "{label}",
            class: "absolute size-3 border border-white/70 bg-black/20 focus:bg-sky-500 pointer-coarse:size-11 {place} {sides}",
            role: "button",
            tabindex: "0",
            "aria-label": label,
            onpointerdown: move |event| {
                event.stop_propagation();
                session.press(&event, config, Grab::Handle(ord));
            },
            onkeydown: move |event| session.key(&event, config, Some(ord)),
        }
    }
}

/// A strip along a side, wider than the line, so that the side is easy to take.
fn bar(ord: Handle, session: Session, config: Config) -> Element {
    rsx! {
        div {
            key: "bar-{ord.bar()}",
            class: "absolute {ord.bar()}",
            onpointerdown: move |event| {
                event.stop_propagation();
                session.press(&event, config, Grab::Handle(ord));
            },
        }
    }
}

impl Handle {
    /// Where the handle sits on the crop, and what it is called: `ReactCrop`'s
    /// words, kept, though its four sides all say "up and down".
    fn handle(self) -> (&'static str, &'static str) {
        match self {
            Self::Nw => (
                "top-0 left-0 -translate-x-1/2 -translate-y-1/2 cursor-nw-resize",
                "Use the arrow keys to move the north west drag handle to change the crop selection area",
            ),
            Self::N => (
                "top-0 left-1/2 -translate-x-1/2 -translate-y-1/2 cursor-n-resize",
                "Use the up and down arrow keys to move the north drag handle to change the crop selection area",
            ),
            Self::Ne => (
                "top-0 right-0 translate-x-1/2 -translate-y-1/2 cursor-ne-resize",
                "Use the arrow keys to move the north east drag handle to change the crop selection area",
            ),
            Self::E => (
                "top-1/2 right-0 translate-x-1/2 -translate-y-1/2 cursor-e-resize",
                "Use the up and down arrow keys to move the east drag handle to change the crop selection area",
            ),
            Self::Se => (
                "right-0 bottom-0 translate-x-1/2 translate-y-1/2 cursor-se-resize",
                "Use the arrow keys to move the south east drag handle to change the crop selection area",
            ),
            Self::S => (
                "bottom-0 left-1/2 -translate-x-1/2 translate-y-1/2 cursor-s-resize",
                "Use the up and down arrow keys to move the south drag handle to change the crop selection area",
            ),
            Self::Sw => (
                "bottom-0 left-0 -translate-x-1/2 translate-y-1/2 cursor-sw-resize",
                "Use the arrow keys to move the south west drag handle to change the crop selection area",
            ),
            Self::W => (
                "top-1/2 left-0 -translate-x-1/2 -translate-y-1/2 cursor-w-resize",
                "Use the up and down arrow keys to move the west drag handle to change the crop selection area",
            ),
        }
    }

    /// The classes of the bar along a side. A corner has none.
    fn bar(self) -> &'static str {
        match self {
            Self::N => {
                "top-0 left-0 h-1.5 w-full -translate-y-1/2 cursor-n-resize pointer-coarse:hidden"
            }
            Self::E => {
                "top-0 right-0 h-full w-1.5 translate-x-1/2 cursor-e-resize pointer-coarse:hidden"
            }
            Self::S => {
                "bottom-0 left-0 h-1.5 w-full translate-y-1/2 cursor-s-resize pointer-coarse:hidden"
            }
            Self::W => {
                "top-0 left-0 h-full w-1.5 -translate-x-1/2 cursor-w-resize pointer-coarse:hidden"
            }
            _ => "",
        }
    }
}
