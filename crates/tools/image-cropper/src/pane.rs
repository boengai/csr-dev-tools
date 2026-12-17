//! The image with the crop box over it: `main`'s `CropPreview`, with the
//! `renderSource` context (`controls`, `setControls`) that `ReactCrop`'s
//! `onChange` and `onComplete` and `onImageLoad` write to.

use dioxus::prelude::*;
use logic_image_crop::{CropState, Rect, View};
use ui::primitives::crop_box::{Crop, CropBox, Size};
use ui::shells::file_processor::use_file_controls;

/// The crop box has this smallest size, `main`'s `minWidth` and `minHeight`.
const MIN: f64 = 10.0;

fn to_rect(crop: Crop) -> Rect {
    Rect {
        x: crop.x,
        y: crop.y,
        width: crop.width,
        height: crop.height,
    }
}

fn to_crop(rect: Rect) -> Crop {
    Crop {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

/// The image as shown is whole pixels, as `img.width` is.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a size the browser measured is at least 0 and far below u32's range, and `as` holds the rest"
)]
fn whole(pixels: f64) -> u32 {
    pixels.round() as u32
}

/// The crop box over the image, drawn from the controls. A drag shows its own
/// crop until the pointer is released and the controls are given it, as
/// `main` shows `crop` and sets the controls on `onComplete`.
#[component]
pub(crate) fn CropPane(url: String, natural: (u32, u32)) -> Element {
    let controls = use_file_controls::<CropState>();
    let mut live = use_signal(|| None::<Crop>);
    let mut sized = use_signal(|| None::<(u32, u32)>);
    let state = controls.get();
    let shown = live().or_else(|| state.crop.map(to_crop));
    rsx! {
        div { class: "bg-grid-texture flex grow items-center justify-center overflow-auto bg-black",
            CropBox {
                src: url,
                alt: "Crop preview",
                crop: shown,
                aspect: state.aspect.ratio(),
                min_width: MIN,
                min_height: MIN,
                on_change: move |crop| live.set(Some(crop)),
                on_complete: move |crop| {
                    live.set(None);
                    controls
                        .edit(Box::new(move |state: &mut CropState| state.committed(to_rect(crop))));
                },
                on_resize: move |size: Size| {
                    // `onImageLoad` the first time the image has a size, then each
                    // size it is shown at, for `img.width` is read at every crop. A
                    // file the browser could not decode has none, and nothing to crop.
                    let display = (whole(size.width), whole(size.height));
                    let before = *sized.peek();
                    if natural.0 > 0 && natural.1 > 0 && before != Some(display) {
                        sized.set(Some(display));
                        controls
                            .edit(
                                Box::new(move |state: &mut CropState| {
                                    if before.is_none() {
                                        state.loaded(View { display, natural });
                                    } else {
                                        state.resized(display);
                                    }
                                }),
                            );
                    }
                },
            }
        }
    }
}
