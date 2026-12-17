//! The Tool's body: the state it holds and the page drawn for it.

use dioxus::prelude::*;
use logic_border_radius::BorderRadius;

use crate::view::Screen;

/// The background the preview starts on, as `main` does.
const PREVIEW_BACKGROUND: &str = "#6366f1";

/// The state of the Tool, which lives as long as the body is shown: the
/// radii, and the preview's background, which is not part of them.
#[component]
pub(crate) fn Generator() -> Element {
    let mut radius = use_signal(BorderRadius::default);
    let mut background = use_signal(|| PREVIEW_BACKGROUND.to_owned());
    rsx! {
        Screen {
            radius: radius(),
            background: background(),
            on_field: move |(corner, axis, text): (_, _, String)| {
                radius.write().set(corner, axis, &text);
            },
            on_asymmetric: move |()| {
                let asymmetric = radius.read().asymmetric;
                radius.write().asymmetric = !asymmetric;
            },
            on_background: move |hex: String| background.set(hex),
        }
    }
}
