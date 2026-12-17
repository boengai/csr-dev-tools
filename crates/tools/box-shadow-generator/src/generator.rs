//! The Tool's body: the state it holds and the page drawn for it.

use dioxus::prelude::*;
use logic_box_shadow::BoxShadow;

use crate::view::Screen;

/// The background the preview starts on, as `main` does.
const PREVIEW_BACKGROUND: &str = "#ffffff";

/// The state of the Tool, which lives as long as the body is shown: the
/// shadow, and the preview's background, which is not part of it.
#[component]
pub(crate) fn Generator() -> Element {
    let mut shadow = use_signal(BoxShadow::default);
    let mut background = use_signal(|| PREVIEW_BACKGROUND.to_owned());
    rsx! {
        Screen {
            shadow: shadow(),
            background: background(),
            on_field: move |(field, text): (_, String)| shadow.write().set(field, &text),
            on_color: move |hex: String| shadow.write().color = hex,
            on_inset: move |()| {
                let inset = shadow.read().inset;
                shadow.write().inset = !inset;
            },
            on_background: move |hex: String| background.set(hex),
        }
    }
}
