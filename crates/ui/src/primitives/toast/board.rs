//! The toasts and where they are drawn, with no browser in it: what happened
//! goes in, and what is on screen and what is being waited for come out.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use self::time::TimeLeft;

mod time;

/// A leaving toast is removed when its 200 ms slide is over (ADR-0034 §6).
/// Its `transitionend` is not waited for: Dioxus cannot say which property
/// ended, and the fade ends before the slide.
const EXIT: Duration = Duration::from_millis(200);
/// A live node is announced when what it holds changes, so it is added empty
/// and filled once the browser has had it for a few frames.
const SPEAK_AFTER: Duration = Duration::from_millis(100);
/// How long a live node stays, as on `main`. A move adds a new node, which
/// stays as long.
const SILENCE_AFTER: Duration = Duration::from_millis(1000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Success,
    Error,
}

impl Kind {
    /// As on `main`.
    fn lifetime(self) -> Duration {
        match self {
            Self::Success => Duration::from_millis(1500),
            Self::Error => Duration::from_millis(3000),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ToastId(u64);

impl ToastId {
    /// For the keys of the nodes that show the toast.
    pub(super) fn key(self) -> u64 {
        self.0
    }
}

/// One modal frame, which is a toast host while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModalId(u32);

impl ModalId {
    pub(crate) fn new() -> Self {
        static MINTED: AtomicU32 = AtomicU32::new(0);
        Self(MINTED.fetch_add(1, Ordering::Relaxed))
    }
}

/// Where the list can be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    Page,
    Modal(ModalId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Speech {
    /// The live node is there, and empty.
    Waiting,
    /// The live node holds the text.
    Speaking,
    /// There is no live node.
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Toast {
    pub(super) id: ToastId,
    pub(super) kind: Kind,
    pub(super) message: String,
    pub(super) leaving: bool,
    /// It has changed host, so its entry has played.
    pub(super) moved: bool,
    speech: Speech,
    time: TimeLeft,
}

/// A live node, and what it holds now.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Announcement {
    pub(super) id: ToastId,
    pub(super) text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WaitFor {
    /// A toast's time on screen.
    Lifetime,
    /// A leaving toast's way out.
    Exit,
    /// Until an empty live node is filled.
    Speak,
    /// Until the live node goes.
    Silence,
}

/// A time to wait out. The view runs one timer per wait, from when the wait
/// first appears until it is gone, and reports it with [`Board::elapsed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wait {
    pub(super) id: ToastId,
    pub(super) what: WaitFor,
    /// Sets a wait apart from an earlier one it must not carry on from.
    round: u32,
    pub(super) delay: Duration,
}

impl Wait {
    /// Two waits with one key are the same wait, with the same timer.
    pub(super) fn key(self) -> String {
        format!("{}-{:?}-{}", self.id.0, self.what, self.round)
    }
}

#[derive(Debug, Default)]
pub(super) struct Board {
    /// Oldest first.
    toasts: Vec<Toast>,
    pushed: u64,
    /// No toast expires: focus is in the region, a pointer rests on the list,
    /// or the window lost focus. As on `main`, they all share this one flag.
    paused: bool,
    /// Focus is in the region, which a pointer leaving it must not undo.
    focus_inside: bool,
    /// How many times the toasts have been resumed.
    resumes: u32,
    /// The open modals, bottom first, as the top layer stacks them.
    modals: Vec<ModalId>,
    /// How many times the list has changed host.
    moves: u32,
}

impl Board {
    pub(super) fn push(&mut self, kind: Kind, message: String, now: Duration) {
        self.pushed += 1;
        let time = TimeLeft::new(kind.lifetime(), (!self.paused).then_some(now));
        self.toasts.push(Toast {
            id: ToastId(self.pushed),
            kind,
            message,
            leaving: false,
            moved: false,
            speech: Speech::Waiting,
            time,
        });
    }

    pub(super) fn newest_first(&self) -> impl Iterator<Item = &Toast> {
        self.toasts.iter().rev()
    }

    pub(super) fn announcements(&self) -> impl Iterator<Item = Announcement> {
        self.newest_first().filter_map(|toast| {
            let text = match toast.speech {
                Speech::Waiting => String::new(),
                // The prefix keeps an exact search for the message from
                // matching here too (ADR-0034 §4).
                Speech::Speaking => format!("Notification {}", toast.message),
                Speech::Done => return None,
            };
            Some(Announcement { id: toast.id, text })
        })
    }

    pub(super) fn waits(&self) -> Vec<Wait> {
        let mut waits = Vec::new();
        for toast in &self.toasts {
            let mut wait = |what, delay, round| {
                waits.push(Wait {
                    id: toast.id,
                    what,
                    round,
                    delay,
                });
            };
            if toast.leaving {
                wait(WaitFor::Exit, EXIT, 0);
            } else if !self.paused {
                wait(WaitFor::Lifetime, toast.time.left(), self.resumes);
            }
            if toast.speech == Speech::Waiting {
                wait(WaitFor::Speak, SPEAK_AFTER, self.moves);
            }
            // A spoken node never moves: a move makes it `Done`.
            if toast.speech != Speech::Done {
                wait(WaitFor::Silence, SILENCE_AFTER, self.moves);
            }
        }
        waits
    }

    pub(super) fn elapsed(&mut self, wait: Wait) {
        match wait.what {
            // A timer can fire after a pause and before it is dropped.
            WaitFor::Lifetime if self.paused || wait.round != self.resumes => {}
            WaitFor::Lifetime => self.dismiss(wait.id),
            WaitFor::Exit => self.toasts.retain(|toast| toast.id != wait.id),
            // An old host's timer that fired before it was dropped.
            WaitFor::Speak | WaitFor::Silence if wait.round != self.moves => {}
            WaitFor::Speak => self.say(wait.id, Speech::Speaking),
            WaitFor::Silence => self.say(wait.id, Speech::Done),
        }
    }

    /// Starts the toast's exit.
    pub(super) fn dismiss(&mut self, id: ToastId) {
        if let Some(toast) = self.toast(id) {
            toast.leaving = true;
        }
    }

    /// Where the list is drawn: in the topmost modal, since a modal makes all
    /// outside it inert.
    pub(super) fn host(&self) -> Host {
        self.modals
            .last()
            .map_or(Host::Page, |&top| Host::Modal(top))
    }

    pub(super) fn modal_shown(&mut self, modal: ModalId, now: Duration) {
        self.change_modals(now, |modals| modals.push(modal));
    }

    pub(super) fn modal_gone(&mut self, modal: ModalId, now: Duration) {
        self.change_modals(now, |modals| modals.retain(|&open| open != modal));
    }

    fn change_modals(&mut self, now: Duration, change: impl FnOnce(&mut Vec<ModalId>)) {
        let before = self.host();
        change(&mut self.modals);
        if self.host() == before {
            return;
        }
        self.moves += 1;
        self.toasts.retain(|toast| !toast.leaving);
        // The old host's nodes are gone, and with them the focus they held.
        self.focus_inside = false;
        self.resume(now);
        for toast in &mut self.toasts {
            toast.moved = true;
            if toast.speech == Speech::Speaking {
                toast.speech = Speech::Done;
            }
        }
    }

    fn say(&mut self, id: ToastId, speech: Speech) {
        if let Some(toast) = self.toast(id) {
            toast.speech = speech;
        }
    }

    fn toast(&mut self, id: ToastId) -> Option<&mut Toast> {
        self.toasts.iter_mut().find(|toast| toast.id == id)
    }
}

#[cfg(test)]
mod tests;
