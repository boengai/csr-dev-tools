//! The Tool's body: the session it holds and the page drawn for it.

use dioxus::prelude::*;
use platform::file::FileRef;

use crate::session::{decoding, use_session};
use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Browser() -> Element {
    let mut session = use_session();
    // Parsing a pasted URI reads all of it, so it waits for the text to change.
    let reading = use_memo(move || decoding(&session.input()));
    rsx! {
        Screen {
            mode: session.mode(),
            file: session.file(),
            input: session.input(),
            decoding: reading(),
            on_files: move |files: Vec<FileRef>| session.add(&files),
            on_input: move |text| session.type_into(text),
            on_mode: move |mode| session.switch(mode),
            on_download: move |()| session.download(),
        }
    }
}
