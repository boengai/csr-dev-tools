//! What a select does when something under it changes: put its list in the
//! top layer, move focus with the highlight, and close it when it can no
//! longer stand.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::popup::{self, Shown};

use super::state::State;

pub(super) fn use_effects(state: &State, disabled: bool) {
    let state = *state;
    use_close_rules(&state, disabled);
    use_placement(&state);
    // Focus follows the highlighted option, as it does in Radix's list.
    use_effect(move || state.focus_highlighted());
}

/// Options that change under an open list, or a select that is disabled
/// while it is open, close it: its rows and highlight are positions in what
/// it opened with.
fn use_close_rules(state: &State, disabled: bool) {
    let state = *state;
    use_effect(move || {
        let changed = *state.options.read() != *state.opened_with.peek();
        if *state.open.peek() && changed {
            state.close();
        }
    });
    use_effect(use_reactive!(|disabled| {
        if disabled && *state.open.peek() {
            state.close();
        }
    }));
}

/// The list is mounted: put it in the top layer, under the trigger.
fn use_placement(state: &State) {
    let mut state = *state;
    use_effect(move || {
        let (Some(layer), Some(list)) = ((state.layer)(), (state.list)()) else {
            return;
        };
        let Some(anchor) = state.trigger.peek().clone() else {
            return;
        };
        match popup::show(&layer) {
            Ok(Shown::TopLayer) => match popup::place_under(&list, &anchor) {
                Ok(placed) => state.side.set(placed),
                Err(error) => warn!("the select's list cannot be placed: {error}"),
            },
            // No `popover` in this browser: the list stays where its CSS puts it.
            Ok(Shown::InPlace) => {}
            Err(error) => {
                // A list that cannot open must not leave the trigger saying it is expanded.
                warn!("the select's list cannot be shown in the top layer: {error}");
                state.close();
                return;
            }
        }
        state.shown.set(true);
    });
}
