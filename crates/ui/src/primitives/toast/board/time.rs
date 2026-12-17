//! Pausing and resuming the toasts' time on screen. Every event comes with a
//! reading of the page's clock, so a resumed toast keeps what it had left.

use std::time::Duration;

use super::Board;

/// What a toast has left of its time on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TimeLeft {
    left: Duration,
    /// The reading its timer started at, while it runs.
    since: Option<Duration>,
}

impl TimeLeft {
    pub(super) fn new(lifetime: Duration, since: Option<Duration>) -> Self {
        Self {
            left: lifetime,
            since,
        }
    }

    /// What is left when the timer starts: on push or on resume.
    pub(super) fn left(self) -> Duration {
        self.left
    }

    fn start(&mut self, now: Duration) {
        self.since = Some(now);
    }

    fn stop(&mut self, now: Duration) {
        if let Some(since) = self.since.take() {
            // A reading before the start, as the host's zero is, takes nothing
            // off.
            self.left = self.left.saturating_sub(now.saturating_sub(since));
        }
    }
}

impl Board {
    /// Focus came into the region, or left it.
    pub(in crate::primitives::toast) fn focus_changed(&mut self, in_region: bool, now: Duration) {
        self.focus_inside = in_region;
        if in_region {
            self.pause(now);
        } else {
            self.resume(now);
        }
    }

    /// Whether no toast expires: a move or a leave of the pointer changes
    /// nothing while this is what it would set.
    pub(in crate::primitives::toast) fn is_paused(&self) -> bool {
        self.paused
    }

    /// A pointer moved over the list. As on `main`, any pointer that moves
    /// there holds every toast: a mouse or a pen hovering, a finger held down
    /// and dragged. On the page no pointer reaches the list, so only a toast in
    /// a modal is ever under one.
    pub(in crate::primitives::toast) fn pointer_moved(&mut self, now: Duration) {
        self.pause(now);
    }

    /// The pointer left the list. As on `main`, that resumes the toasts unless
    /// focus is in the region, where a toast is being read or tabbed through.
    pub(in crate::primitives::toast) fn pointer_left(&mut self, now: Duration) {
        if self.focus_inside {
            return;
        }
        self.resume(now);
    }

    /// The window lost focus.
    pub(in crate::primitives::toast) fn window_blurred(&mut self, now: Duration) {
        self.pause(now);
    }

    /// The window got focus back. It resumes the toasts even while one has
    /// focus, as on `main`, whose window and region share one pause.
    pub(in crate::primitives::toast) fn window_focused(&mut self, now: Duration) {
        self.resume(now);
    }

    /// As on `main`, whose listeners are there only while a toast shows, a
    /// pause with none showing changes nothing: neither a window blur nor F8
    /// focusing the empty list. A second pause changes nothing either: a
    /// stopped toast has no start left to count from.
    fn pause(&mut self, now: Duration) {
        if self.toasts.is_empty() {
            return;
        }
        self.paused = true;
        for toast in &mut self.toasts {
            toast.time.stop(now);
        }
    }

    /// Each toast starts again with what it had left, in a new wait, so the
    /// view starts a new timer.
    pub(super) fn resume(&mut self, now: Duration) {
        if !self.paused {
            return;
        }
        self.paused = false;
        self.resumes += 1;
        for toast in &mut self.toasts {
            toast.time.start(now);
        }
    }
}
