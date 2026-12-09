//! The one removal the Tool keeps: of the image on show, `main`'s
//! `strippedCacheRef`. A change of background reuses it, and a run asked for
//! while it is under way waits for the same one. One that failed is not kept,
//! so the next run tries again, as on `main`.
//!
//! A removal that is under way for an image no longer on show, because another
//! was chosen or the dialog closed, is stopped, where `main` lets it finish
//! first (#927): the worker has one job at a time, and the next image would wait
//! behind it. Stopping it is the caller's `stop`, which terminates the worker.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

use ui::shells::file_processor::Source;

/// The cut-out's PNG, or why there is none.
pub(crate) type Cut = Result<Rc<[u8]>, String>;

/// A removal, under way or done. Waiting on it and dropping the wait leaves it
/// running.
#[derive(Clone, Default)]
pub(crate) struct Pending(Rc<RefCell<State>>);

#[derive(Default)]
struct State {
    cut: Option<Cut>,
    waiting: Vec<Waker>,
}

impl Pending {
    /// Ends the removal, and tells whoever waits.
    pub(crate) fn finish(&self, cut: Cut) {
        let waiting = {
            let mut state = self.0.borrow_mut();
            state.cut = Some(cut);
            std::mem::take(&mut state.waiting)
        };
        waiting.into_iter().for_each(Waker::wake);
    }

    fn failed(&self) -> bool {
        matches!(self.0.borrow().cut, Some(Err(_)))
    }

    /// Whether the removal has ended, with a cut-out or without.
    fn is_over(&self) -> bool {
        self.0.borrow().cut.is_some()
    }
}

impl Future for Pending {
    type Output = Cut;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Cut> {
        let mut state = self.0.borrow_mut();
        if let Some(cut) = &state.cut {
            return Poll::Ready(cut.clone());
        }
        state.waiting.push(context.waker().clone());
        Poll::Pending
    }
}

thread_local! {
    /// The image whose removal is kept, and the removal. The image is not kept
    /// alive by this: its file goes when the shell lets go of it.
    static KEPT: RefCell<Option<(Weak<Source>, Pending)>> = const { RefCell::new(None) };
}

/// The removal of `source`'s background: the one kept for it, or else a new one
/// that `start` begins, which replaces whatever was kept. A kept removal that is
/// still under way is of another image, and `stop` ends it first, before `start`
/// asks for the new one: `stop` ends whatever the worker is doing.
pub(crate) fn of(
    source: &Rc<Source>,
    start: impl FnOnce(&Source, Pending),
    stop: impl FnOnce(),
) -> Pending {
    let kept = KEPT.with_borrow(|kept| {
        kept.as_ref()
            .filter(|(of, pending)| {
                std::ptr::eq(of.as_ptr(), Rc::as_ptr(source)) && !pending.failed()
            })
            .map(|(_, pending)| pending.clone())
    });
    if let Some(pending) = kept {
        return pending;
    }
    forget(stop);
    let pending = Pending::default();
    KEPT.set(Some((Rc::downgrade(source), pending.clone())));
    start(source, pending.clone());
    pending
}

/// Drops what is kept: the dialog closed, and the cut-out goes with it. A removal
/// still under way is stopped by `stop`, since nobody will ask for it.
pub(crate) fn forget(stop: impl FnOnce()) {
    if let Some((_, pending)) = KEPT.take()
        && !pending.is_over()
    {
        stop();
    }
}
