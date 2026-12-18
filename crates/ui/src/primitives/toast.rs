#![doc = include_str!("toast.md")]

mod board;
mod layer;
mod swipe;
#[cfg(test)]
mod tests;
mod view;

use std::time::Duration;

use dioxus::prelude::*;

use self::board::{Board, Kind};
pub(crate) use self::board::{Host, ModalId};
pub(crate) use self::view::ToastOutlet;
pub use self::view::Toaster;

/// The one list of toasts, whichever host draws it.
static BOARD: GlobalSignal<Board> = Signal::global(Board::default);

/// Says an action worked, such as a copy or a download. Call it from an event
/// handler or a task: outside Dioxus's runtime it panics.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::toast;
/// fn copy_button() -> Element {
///     rsx! {
///         button { onclick: move |_| toast::success("Copied to clipboard"), "Copy" }
///     }
/// }
/// ```
pub fn success(message: impl Into<String>) {
    BOARD.write().push(Kind::Success, message.into(), now());
}

/// Says an action failed, such as reading a file. Bad input is not an action:
/// it shows in the Tool's status slot (`docs/ux/README.md`). Call it from an
/// event handler or a task: outside Dioxus's runtime it panics.
pub fn error(message: impl Into<String>) {
    BOARD.write().push(Kind::Error, message.into(), now());
}

/// A modal is on screen: until it goes, or one opens over it, it hosts the
/// list.
pub(crate) fn modal_shown(modal: ModalId) {
    BOARD.write().modal_shown(modal, now());
}

/// A modal has closed, or was unmounted. One that never hosted changes
/// nothing.
pub(crate) fn modal_gone(modal: ModalId) {
    BOARD.write().modal_gone(modal, now());
}

/// A reading of the page's clock, which the board keeps time with. The host has
/// no clock, so there every reading is zero, and a pause takes no time off.
fn now() -> Duration {
    platform::clock::now().unwrap_or_default()
}
