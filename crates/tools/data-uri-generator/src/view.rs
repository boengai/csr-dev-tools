//! What the Tool draws, in the order `main` lays it out: the file added or the
//! way to add one, or the pasted URI and the file it is, with the buttons that
//! move between them. Whatever the visitor typed or a file is named is a text
//! node or an attribute value, so it is never read as markup.

use std::rc::Rc;

use dioxus::prelude::*;
use logic_data_uri::Encoded;
use platform::file::FileRef;
use ui::components::button::Button;
use ui::shells::file_processor::{Picker, UploadArea};

use crate::session::{DECODE, Decoding, ENCODE, Mode};

mod decode;
mod encode;

use decode::DecodeView;
use encode::EncodeView;

/// The button that goes back to adding a file.
const ENCODE_BACK: &str = "Encode a file";
/// The picker that replaces the file added.
const CHOOSE_ANOTHER: &str = "Choose another file";

/// Where the picker takes any file: `main`'s `accept="*/*"`.
const ANY_FILE: &str = "*/*";

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    mode: Mode,
    file: Option<Rc<Encoded>>,
    input: String,
    decoding: Decoding,
    on_files: Callback<Vec<FileRef>>,
    on_input: EventHandler<String>,
    on_mode: EventHandler<Mode>,
    on_download: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            match (mode, file) {
                (Mode::Decode, _) => rsx! {
                    Button { on_click: move |()| on_mode.call(Mode::Encode), "{ENCODE_BACK}" }
                    DecodeView {
                        input,
                        decoding,
                        on_input,
                        on_download,
                    }
                },
                (Mode::Encode, Some(file)) => rsx! {
                    div { class: "flex flex-col gap-2 tablet:flex-row",
                        div { class: "flex-1",
                            Picker {
                                label: CHOOSE_ANOTHER.to_owned(),
                                name: "data-uri-replace".to_owned(),
                                accept: ANY_FILE,
                                on_files,
                            }
                        }
                        div { class: "flex-1",
                            Button { block: true, on_click: move |()| on_mode.call(Mode::Decode), "{DECODE}" }
                        }
                    }
                    EncodeView { file }
                },
                (Mode::Encode, None) => rsx! {
                    UploadArea {
                        label: ENCODE,
                        noun: "file",
                        accept: ANY_FILE,
                        on_files,
                    }
                    Button { on_click: move |()| on_mode.call(Mode::Decode), "{DECODE}" }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests;
