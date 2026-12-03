//! The Tool's body: the state it holds and the page drawn for it.

use dioxus::prelude::*;
use logic_gradient::{Gradient, GradientType};

use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown: the
/// gradient, whose stops are added and taken away.
#[component]
pub(crate) fn Generator() -> Element {
    let mut gradient = use_signal(Gradient::default);
    rsx! {
        Screen {
            gradient: gradient(),
            on_kind: move |value: String| {
                if let Some(kind) = GradientType::from_value(&value) {
                    gradient.write().kind = kind;
                }
            },
            on_angle: move |text: String| gradient.write().set_angle(&text),
            on_color: move |(index, hex): (usize, String)| gradient.write().set_color(index, &hex),
            on_position: move |(index, text): (usize, String)| {
                gradient.write().set_position(index, &text);
            },
            on_add: move |()| gradient.write().add_stop(),
            on_remove: move |index| gradient.write().remove_stop(index),
        }
    }
}
