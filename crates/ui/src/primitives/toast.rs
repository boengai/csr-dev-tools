#![doc = include_str!("toast.md")]

mod board;
#[cfg(test)]
mod tests;
mod view;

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
    BOARD.write().push(Kind::Success, message.into());
}

/// Says an action failed, such as reading a file. Bad input is not an action:
/// it shows in the Tool's status slot (`docs/ux/README.md`). Call it from an
/// event handler or a task: outside Dioxus's runtime it panics.
pub fn error(message: impl Into<String>) {
    BOARD.write().push(Kind::Error, message.into());
}

/// A modal is on screen: until it goes, or one opens over it, it hosts the
/// list.
pub(crate) fn modal_shown(modal: ModalId) {
    BOARD.write().modal_shown(modal);
}

/// A modal has closed, or was unmounted. One that never hosted changes
/// nothing, and is not worth waking the list for.
pub(crate) fn modal_gone(modal: ModalId) {
    if BOARD.peek().has_modal(modal) {
        BOARD.write().modal_gone(modal);
    }
}
