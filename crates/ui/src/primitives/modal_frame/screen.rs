//! What the modal frame holds in the browser: the mounted `<dialog>` and,
//! while it is shown, all that must be undone to take it away.

use std::time::Duration;

use dioxus::events::MountedEvent;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::events::{Listener, on_transition_end};
use platform::focus::{FocusReturn, focus, wrap_fallen_tab, wrap_tab};
use platform::scroll_lock::ScrollLock;
use platform::timers::Timeout;
use platform::{ElementRef, Error, dialog};

use super::lifecycle::Event;

/// How long the frame waits for the exit's `transitionend` (ADR-0034 §8).
/// The transition takes 200 ms.
const EXIT_TIMEOUT: Duration = Duration::from_millis(400);

#[derive(Default)]
pub(super) struct Screen {
    dialog: Option<ElementRef>,
    shown: Option<Shown>,
    exit_timeout: Option<Timeout>,
    #[cfg(test)]
    stood_in: bool,
}

impl Screen {
    /// A host test's stand-in browser shows the dialog and ends its exit.
    #[cfg(test)]
    pub(super) fn stand_in(&mut self) {
        self.stood_in = true;
    }

    pub(super) fn mounted(&mut self, event: &MountedEvent) {
        self.dialog = ElementRef::from_mounted(event)
            .inspect_err(|error| warn!("the modal's <dialog> cannot be reached: {error}"))
            .ok();
    }

    /// Shows the dialog. With `focus_dialog`, focus then goes to the dialog
    /// itself; without, it stays where `showModal()` put it.
    pub(super) fn show(&mut self, send: Callback<Event>, focus_dialog: bool) -> Result<(), Error> {
        #[cfg(test)]
        if self.stood_in {
            return Ok(());
        }
        let dialog = self.dialog.clone().ok_or(Error::Unsupported)?;
        self.shown = Some(Shown::open(dialog, send, focus_dialog)?);
        Ok(())
    }

    /// Starts the wait for the exit. Returns the event that ends it at once
    /// when no timeout can be set, so a closing dialog never stays behind.
    pub(super) fn start_exit(&mut self, send: Callback<Event>) -> Option<Event> {
        #[cfg(test)]
        if self.stood_in {
            return None;
        }
        match Timeout::start(EXIT_TIMEOUT, move || send.call(Event::ExitFinished)) {
            Ok(timeout) => {
                self.exit_timeout = Some(timeout);
                None
            }
            Err(error) => {
                warn!("the modal's exit cannot be timed: {error}");
                Some(Event::ExitFinished)
            }
        }
    }

    pub(super) fn cancel_exit(&mut self) {
        self.exit_timeout = None;
    }

    /// Closes the dialog, unlocks scroll and gives focus back.
    pub(super) fn take_down(&mut self) {
        self.exit_timeout = None;
        self.shown = None;
    }
}

/// A dialog on screen. Dropping it takes it down, so a frame unmounted while
/// open leaves nothing behind.
struct Shown {
    dialog: ElementRef,
    listeners: Vec<Listener>,
    focus_return: Option<FocusReturn>,
    scroll_lock: Option<ScrollLock>,
}

impl Shown {
    fn open(element: ElementRef, send: Callback<Event>, focus_dialog: bool) -> Result<Self, Error> {
        // Before `show_modal`, while focus is still on the opener.
        let focus_return = report(FocusReturn::remember());
        let listeners = vec![
            dialog::on_cancel(&element, move |cancel| {
                // Only a `cancel` the frame can hold is a request to close.
                // When the browser's own cannot be, the dialog closes now and
                // `close` reports it. A file input's `cancel`, which bubbles
                // to here when its picker is dismissed, cannot be either.
                if cancel.prevent_default() {
                    send.call(Event::UserAsked);
                }
            })?,
            dialog::on_close(&element, move || send.call(Event::ClosedByBrowser))?,
            on_transition_end(&element, move || send.call(Event::ExitFinished))?,
            wrap_tab(&element)?,
            // Focus falls to `<body>` when the focused element is removed.
            wrap_fallen_tab(&element)?,
        ];
        dialog::show_modal(&element)?;
        let scroll_lock = report(ScrollLock::acquire());
        if focus_dialog {
            report(focus(&element));
        }
        Ok(Self {
            dialog: element,
            listeners,
            focus_return,
            scroll_lock,
        })
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        // First, so the `close` below is not reported as the browser's.
        self.listeners.clear();
        report(dialog::close(&self.dialog));
        self.scroll_lock = None;
        // After `close`: until then the rest of the page is inert.
        if let Some(focus_return) = self.focus_return.take() {
            report(focus_return.restore());
        }
    }
}

/// For a step the modal can go on without: a failure is logged.
fn report<T>(step: Result<T, Error>) -> Option<T> {
    step.inspect_err(|error| warn!("the modal frame: {error}"))
        .ok()
}
