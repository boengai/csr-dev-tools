//! A modal `<dialog>`: open, close, and the two events the modal frame
//! listens for (ADR-0034 §3). And the browser's own yes-or-no prompt.
//!
//! Two answers ADR-0034 left open, checked in Chrome with a probe app:
//!
//! - **Can the frame cancel `cancel` to run its exit on Escape?** Yes:
//!   Escape, and a second Escape during the exit, were both prevented and
//!   the exit ran. The HTML spec's close watchers still let a browser make
//!   `cancel` not cancelable when there was no user activation since the
//!   last one (not seen in the probe). Then [`Cancel::prevent_default`]
//!   returns `false` and a native `close` follows at once.
//! - **What if a native `close` arrives first?** The dialog is already
//!   closed and out of the top layer, so the frame stops its exit (drops
//!   its [`Timeout`](crate::timers::Timeout)) and unmounts now. [`close`] on
//!   a closed dialog does nothing, so a late call is harmless.

use crate::events::Listener;
use crate::{ElementRef, Error};

/// Opens the `<dialog>` as a modal: in the top layer, with the rest of the
/// page inert.
pub fn show_modal(dialog: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        as_dialog(dialog)?
            .show_modal()
            .map_err(Error::thrown("HTMLDialogElement.showModal"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = dialog;
        Err(Error::Unsupported)
    }
}

/// Closes the `<dialog>`. Closing a closed dialog does nothing.
pub fn close(dialog: &ElementRef) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        as_dialog(dialog)?.close();
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = dialog;
        Err(Error::Unsupported)
    }
}

/// Asks `message` in the browser's own prompt, with OK and Cancel, and waits
/// for the answer: nothing else on the page runs until it is closed. `true` is
/// OK. A browser that shows no prompt (a sandboxed frame, or a user who told it
/// to stop asking) answers `false` at once, so the caller does nothing.
pub fn confirm(message: &str) -> Result<bool, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::globals::window()?
            .confirm_with_message(message)
            .map_err(Error::thrown("Window.confirm"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
        Err(Error::Unsupported)
    }
}

/// A `cancel` event: the user asked to close the dialog, with Escape or
/// the browser's own close request.
pub struct Cancel {
    #[cfg(target_arch = "wasm32")]
    event: web_sys::Event,
    #[cfg(not(target_arch = "wasm32"))]
    _host: (),
}

impl Cancel {
    /// Keeps the dialog open, so the caller can run its exit first.
    /// Returns whether the browser honoured it. When it returns `false`,
    /// the dialog closes now and a `close` event follows.
    pub fn prevent_default(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.event.prevent_default();
            self.event.default_prevented()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            false
        }
    }
}

/// Calls `handler` on each `cancel` event of the `<dialog>`, until the
/// returned [`Listener`] is dropped.
pub fn on_cancel(
    dialog: &ElementRef,
    mut handler: impl FnMut(&Cancel) + 'static,
) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        as_dialog(dialog)?;
        Listener::add(dialog, "cancel", move |event| {
            handler(&Cancel { event });
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (dialog, &mut handler);
        Err(Error::Unsupported)
    }
}

/// Calls `handler` each time the `<dialog>` closes, whoever closed it,
/// until the returned [`Listener`] is dropped.
pub fn on_close(
    dialog: &ElementRef,
    mut handler: impl FnMut() + 'static,
) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        as_dialog(dialog)?;
        Listener::add(dialog, "close", move |_| handler())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (dialog, &mut handler);
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
fn as_dialog(dialog: &ElementRef) -> Result<&web_sys::HtmlDialogElement, Error> {
    use wasm_bindgen::JsCast;
    dialog.element().dyn_ref().ok_or(Error::WrongElement {
        expected: "a <dialog>",
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        let dialog = ElementRef::host();
        assert_eq!(show_modal(&dialog), Err(Error::Unsupported));
        assert_eq!(close(&dialog), Err(Error::Unsupported));
        assert_eq!(confirm("Delete?"), Err(Error::Unsupported));
        assert!(on_cancel(&dialog, |_| {}).is_err_and(|e| e == Error::Unsupported));
        assert!(on_close(&dialog, || {}).is_err_and(|e| e == Error::Unsupported));
    }
}
