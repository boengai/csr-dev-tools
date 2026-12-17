//! What a menu does when something under it changes: put its list in the top
//! layer, move focus with the highlight, and close it when it can no longer
//! stand.

use dioxus::prelude::*;

use super::state::{State, labels};
use crate::primitives::popup::Put;

pub(super) fn use_effects(state: &State, disabled: bool) {
    let state = *state;
    use_close_rules(&state, disabled);
    use_placement(&state);
    // Focus follows the highlighted item, as it does in Radix's menu.
    use_effect(move || state.focus_highlighted());
}

/// Labels that change under an open menu, or a menu that is disabled while it
/// is open, close it: its rows and highlight are positions in what it opened
/// with.
fn use_close_rules(state: &State, disabled: bool) {
    let state = *state;
    // One effect for both: it reads the items, and `disabled` is its input.
    use_effect(use_reactive!(|disabled| {
        let labels_changed = labels(&state.items.read()) != *state.opened_with.peek();
        if *state.open.peek() && (labels_changed || disabled) {
            state.close();
        }
    }));
}

/// The list is mounted: put it in the top layer, under the trigger.
fn use_placement(state: &State) {
    let state = *state;
    use_effect(move || {
        if state.popup.put_up("menu") == Put::Failed {
            // A menu that cannot open must not leave the trigger saying it is expanded.
            state.close();
        }
    });
}
