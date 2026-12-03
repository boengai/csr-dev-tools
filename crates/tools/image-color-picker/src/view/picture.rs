//! The image, and the points on it that the visitor points at and clicks.

use std::rc::Rc;

use dioxus::html::MountedData;
use dioxus::prelude::*;

use crate::session::Point;

/// What the image is called to a screen reader.
pub(super) const ALT: &str = "Image to pick colors from";

/// The image added. The pointer's place is told with how large the image is
/// shown, which the page decides (it is scaled to fit the pane and
/// `max-h-[500px]`, by one factor on both sides, so it is never stretched).
///
/// The `<img>` has no border or padding of its own, so the place of the
/// pointer on it is its place on the picture. The border is the wrapper's.
#[component]
pub(super) fn Picture(
    url: String,
    on_pick: EventHandler<Point>,
    on_hover: EventHandler<Point>,
) -> Element {
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let told = move |event: &MouseEvent, handler: EventHandler<Point>| {
        let at = event.element_coordinates();
        let Some(element) = element.peek().clone() else {
            return;
        };
        spawn(async move {
            // The size is read when the pointer is, since the pane can be
            // resized between one event and the next.
            if let Ok(rect) = element.get_client_rect().await {
                handler.call(Point {
                    offset: (at.x, at.y),
                    shown: (rect.size.width, rect.size.height),
                });
            }
        });
    };
    rsx! {
        div { class: "relative overflow-auto rounded-lg border border-gray-800",
            img {
                class: "block max-h-[500px] max-w-full cursor-crosshair",
                alt: ALT,
                src: "{url}",
                onmounted: move |event| element.set(Some(event.data())),
                onclick: move |event| told(&event, on_pick),
                onmousemove: move |event| told(&event, on_hover),
            }
        }
    }
}
