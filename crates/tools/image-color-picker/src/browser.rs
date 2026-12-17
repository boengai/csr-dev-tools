//! The Tool's body: the session it holds and the page drawn for it.

use dioxus::prelude::*;
use platform::file::FileRef;

use crate::session::use_session;
use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Browser() -> Element {
    let mut session = use_session();
    rsx! {
        Screen {
            url: session.url(),
            hover: session.hover(),
            palette: session.palette(),
            on_files: move |files: Vec<FileRef>| session.add(&files),
            on_pick: move |point| session.pick(point),
            on_hover: move |point| session.look_at(point),
            on_clear: move |()| session.clear(),
        }
    }
}
