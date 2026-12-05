#![doc = include_str!("crop_box.md")]

mod contain;
mod drag;
mod geometry;
mod gesture;
mod keys;
mod parts;
mod session;

use dioxus::prelude::*;
use platform::ElementRef;

use self::geometry::Grab;
pub use self::geometry::{Crop, Size};
use self::parts::{mask, selection};
use self::session::{Config, use_session};

/// An image with a crop drawn over it, that a person moves and resizes with a
/// pointer, a finger or the arrow keys. The owner holds the crop.
///
/// `crop`, and every crop the box tells the owner of, is in pixels of the
/// image as it is shown, from its top left corner; `aspect` is width over
/// height. `on_change` is told on every move, `on_complete` when the pointer is
/// released or a key is pressed. `on_resize` is told the size the image is
/// shown at, each time it changes, once it has one.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::crop_box::{Crop, CropBox};
/// fn crop(src: String) -> Element {
///     let mut crop = use_signal(|| None::<Crop>);
///     rsx! {
///         CropBox {
///             src,
///             alt: "Crop preview",
///             crop: crop(),
///             min_width: 10.0,
///             min_height: 10.0,
///             on_change: move |next| crop.set(Some(next)),
///             on_complete: move |_| {},
///             on_resize: move |_| {},
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5).
#[component]
pub fn CropBox(
    src: String,
    alt: String,
    crop: ReadSignal<Option<Crop>>,
    #[props(default)] aspect: Option<f64>,
    min_width: f64,
    min_height: f64,
    on_change: EventHandler<Crop>,
    on_complete: EventHandler<Crop>,
    on_resize: EventHandler<Size>,
) -> Element {
    let mut session = use_session();
    let mut latest = session.latest;
    use_effect(move || latest.set(crop()));
    let config = Config {
        aspect,
        min_width,
        min_height,
        on_change,
        on_complete,
    };
    let shown = crop().filter(|crop| crop.width > 0.0 || crop.height > 0.0);
    rsx! {
        div {
            class: "relative inline-block max-w-full cursor-crosshair touch-none select-none",
            onmounted: move |event| {
                session.frame.set(ElementRef::from_mounted(&event).ok());
                session.mounted.set(Some(event.data()));
            },
            onpointerdown: move |event| session.press(&event, config, Grab::Draw),
            onpointermove: move |event| session.moved(&event, config),
            onpointerup: move |event| session.release(&event, config),
            onpointercancel: move |event| session.release(&event, config),
            div { class: "overflow-hidden",
                // The image is measured, not the frame: in a column that
                // stretches its children the frame is wider than the image.
                img {
                    class: "block max-h-[65vh] max-w-full",
                    alt,
                    src,
                    draggable: "false",
                    onresize: move |event| {
                        if let Ok(size) = event.get_border_box_size() {
                            let size = Size {
                                width: size.width,
                                height: size.height,
                            };
                            if size.width > 0.0 && size != *session.size.peek() {
                                session.size.set(size);
                                on_resize.call(size);
                            }
                        }
                    },
                }
            }
            if let Some(crop) = shown {
                {mask(crop)}
                {selection(crop, session, config)}
            }
        }
    }
}

#[cfg(test)]
mod tests;
