//! An input error that only an output's own, slower step can find. SVG
//! Viewer's is "No <svg> element found": it is known once the bridge has made
//! the SVG-only pass, which a synchronous `compute` cannot call. It shows in
//! the status slot, as a `compute` error does, and never in the pane or a toast
//! (`docs/ux/transformer.md`).
//!
//! The shell provides the slot ([`use_late_error`]) and an output that has such
//! an error says it while it is drawn ([`use_late_report`]).

use dioxus::prelude::*;

/// The error the output has found, if it has.
#[derive(Clone, Copy)]
struct Late(Signal<Option<String>>);

/// Makes the slot for the output to say its error in, and reads it.
pub(super) fn use_late_error() -> Option<String> {
    let late = use_signal(|| None);
    use_context_provider(|| Late(late));
    late.cloned()
}

/// Says `message` is the Tool's error for as long as the component that calls
/// this is drawn, and none once it is not. In a place with no shell it says
/// nothing.
pub(in crate::shells::transformer) fn use_late_report(message: Option<&str>) {
    let message = message.map(str::to_owned);
    let slot = try_use_context::<Late>();
    use_effect(use_reactive!(|message| {
        if let Some(Late(mut late)) = slot {
            late.set(message);
        }
    }));
    // The shell may be gone first, and its slot with it.
    use_drop(move || {
        if let Some(Late(mut late)) = slot
            && let Ok(mut late) = late.try_write()
        {
            *late = None;
        }
    });
}

#[cfg(test)]
mod tests;
