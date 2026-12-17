//! The Tool's body: the state it holds and the page drawn for it.

use std::time::Duration;

use dioxus::prelude::*;
use logic_color_converter::{Converter as State, Format, Typed};
use platform::timers::Timeout;

use crate::view::Screen;

/// How long the visitor must pause before a typed box is converted, as on
/// `main`'s `useToolComputation`.
const DEBOUNCE: Duration = Duration::from_millis(300);

/// A colour of its own choosing, which `main` converts when the Tool opens.
/// Without `crypto` the Tool opens with its boxes empty.
fn seed() -> State {
    let mut rgb = [0_u8; 3];
    match platform::random::fill(&mut rgb) {
        Ok(()) => State::seeded(rgb[0], rgb[1], rgb[2]),
        Err(_) => State::default(),
    }
}

/// The state of the Tool, which lives as long as the body is shown. A typed
/// box is converted after the pause: the timer is held here, and typing again
/// or emptying the box replaces it, so only the last of a burst of keystrokes
/// is converted. A picked colour is converted at once.
#[component]
pub(crate) fn Converter() -> Element {
    let mut state = use_signal(seed);
    let mut pending = use_signal(|| None::<Timeout>);
    rsx! {
        Screen {
            state: state(),
            on_type: move |(format, value): (Format, String)| {
                let typed = state.write().type_into(format, value.clone());
                if typed == Typed::Blank {
                    pending.set(None);
                    return;
                }
                let later = value.clone();
                match Timeout::start(DEBOUNCE, move || state.write().settle(format, &later)) {
                    Ok(timeout) => pending.set(Some(timeout)),
                    // The host has no timers, so it converts at once.
                    Err(_) => state.write().settle(format, &value),
                }
            },
            on_pick: move |hex: String| {
                pending.set(None);
                state.write().settle(Format::Hex, &hex);
            },
        }
    }
}
