//! An input error that only an output's own, slower step can find. SVG
//! Viewer's is "No <svg> element found": it is known once the bridge has made
//! the SVG-only pass, which a synchronous `compute` cannot call. It shows in
//! the status slot, as a `compute` error does, and never in the pane or a toast
//! (`docs/ux/transformer.md`).
//!
//! The shell provides the slot ([`use_late_error`]) and an output that has such
//! an error says it while it is drawn ([`use_late_report`]).
//!
//! An output may also have something to say of a result it only has later, and
//! something to offer for its error ([`use_late_extras_report`]): a diagram's
//! notices, and the button that repairs its source.

use dioxus::prelude::*;

use super::run::Transform;

/// The error the output has found, if it has.
#[derive(Clone, Copy)]
struct Late(Signal<Option<String>>);

/// Makes the slot for the output to say its error in, and reads it.
pub(super) fn use_late_error() -> Option<String> {
    let late = use_signal(|| None);
    use_context_provider(|| Late(late));
    late.cloned()
}

/// Draws what the status slot offers for a late error, given the pipeline and
/// the error. A function pointer, so only a Tool that offers something holds
/// the drawing.
#[derive(Clone, Copy)]
pub(super) struct Action(pub(super) fn(Transform, &str) -> Element);

impl PartialEq for Action {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// What the output says besides its error.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Extras {
    pub(super) notices: Vec<String>,
    pub(super) action: Option<Action>,
}

#[derive(Clone, Copy)]
struct LateExtras(Signal<Extras>);

/// Makes the slot for the output's [`Extras`], and reads it.
pub(super) fn use_late_extras() -> Extras {
    let extras = use_signal(Extras::default);
    use_context_provider(|| LateExtras(extras));
    extras.cloned()
}

/// Says the Tool's late `notices`, and the `action` for its late error, for as
/// long as the component that calls this is drawn.
pub(in crate::shells::transformer) fn use_late_extras_report(
    notices: Vec<String>,
    action: Option<Action>,
) {
    let said = Extras { notices, action };
    let slot = try_use_context::<LateExtras>();
    use_effect(use_reactive!(|said| {
        if let Some(LateExtras(mut late)) = slot {
            late.set(said);
        }
    }));
    use_drop(move || {
        if let Some(LateExtras(mut late)) = slot
            && let Ok(mut late) = late.try_write()
        {
            *late = Extras::default();
        }
    });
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
pub(super) mod tests;
