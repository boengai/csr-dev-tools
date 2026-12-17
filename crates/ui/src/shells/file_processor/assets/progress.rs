//! How far a run has got, which the Tool reports and the Process button shows
//! ("Generating 12/40"): `main`'s `report`.

use dioxus::prelude::*;

/// Given to a Tool's run to say how many steps of how many it has done. A run
/// that a newer one overtook, or that has finished, reports into nothing, as
/// `main`'s `report` does with `ifFresh`.
#[derive(Clone, Copy)]
pub struct Progress {
    shown: Signal<Option<(usize, usize)>>,
    latest: Signal<u64>,
    pending: Signal<bool>,
    ticket: u64,
}

impl Progress {
    pub(super) fn new(
        shown: Signal<Option<(usize, usize)>>,
        latest: Signal<u64>,
        pending: Signal<bool>,
        ticket: u64,
    ) -> Self {
        Self {
            shown,
            latest,
            pending,
            ticket,
        }
    }

    /// `current` of `total` steps are done.
    pub fn report(&self, current: usize, total: usize) {
        let mut shown = self.shown;
        // A run that outlives the shell has nothing to report into.
        let awaited = self.pending.try_peek().is_ok_and(|pending| *pending)
            && self
                .latest
                .try_peek()
                .is_ok_and(|latest| *latest == self.ticket);
        if awaited && let Ok(mut shown) = shown.try_write() {
            *shown = Some((current, total));
        }
    }
}
