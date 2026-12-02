//! What the Tool holds, and how each thing the visitor does changes it: the
//! `useState` of `main`'s `DataUriGenerator.tsx` and its handlers, apart from
//! the drawing. The state is a handful of signals, so the session is `Copy`
//! and its methods are what the body's callbacks call.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use logic_data_uri::{
    Decoded, Encoded, can_read, encode_file, extension, file_bytes, parse_data_uri, trim,
};
use platform::file::FileRef;
use ui::primitives::toast;

/// The tile's button that opens the Tool to add a file, and its button that
/// opens it to decode.
pub(crate) const ENCODE: &str = "Select file to encode";
pub(crate) const DECODE: &str = "Decode Data URI";

/// What the dialog holds: `main`'s two dialogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    /// A file added, or the upload area for one.
    #[default]
    Encode,
    /// A data URI pasted, and the file it is.
    Decode,
}

/// The mode the tile's last button asked for, which the body takes when it is
/// made. The frame tells the Tool the button before it renders the body.
static ASKED: GlobalSignal<Mode> = Signal::global(Mode::default);

/// A tile button was pressed, by its place in the tile.
pub(crate) fn opened_by(place: usize) {
    *ASKED.write() = if place == 1 {
        Mode::Decode
    } else {
        Mode::Encode
    };
}

/// What a pasted data URI is, once it is trimmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Decoding {
    /// Nothing pasted: no error, and nothing to show.
    Empty,
    /// Not a data URI: the status slot says so, and nothing is shown or
    /// downloaded.
    Invalid,
    Ready(Rc<Decoded>),
}

/// `useToolComputation`'s `parseDataUri(val.trim())`, with an empty input as no
/// error.
pub(crate) fn decoding(input: &str) -> Decoding {
    let text = trim(input);
    if text.is_empty() {
        return Decoding::Empty;
    }
    parse_data_uri(text).map_or(Decoding::Invalid, |decoded| {
        Decoding::Ready(Rc::new(decoded))
    })
}

/// What a press of Download did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Download {
    /// There was nothing decoded to download.
    Nothing,
    /// The file `decoded.<extension>` was handed to the browser.
    Saved(String),
    /// The URI does not decode to a file, or the browser would not save it.
    Failed,
}

/// The bytes the pasted URI decodes to as `decoded.<extension>`, handed to
/// `save` with their type and name, which says whether the browser took them.
pub(crate) fn download_with(input: &str, save: impl FnOnce(&[u8], &str, &str) -> bool) -> Download {
    let Decoding::Ready(decoded) = decoding(input) else {
        return Download::Nothing;
    };
    let name = format!("decoded.{}", extension(&decoded.mime_type));
    match file_bytes(trim(input)) {
        Some(bytes) if save(&bytes, &decoded.mime_type, &name) => Download::Saved(name),
        _ => Download::Failed,
    }
}

/// The Tool's state, which lives as long as the body is shown.
#[derive(Clone, Copy)]
pub(crate) struct Session {
    mode: Signal<Mode>,
    file: Signal<Option<Rc<Encoded>>>,
    input: Signal<String>,
    /// Counts the files asked for, so that a file read after a newer one, or
    /// after the dialog closed, is dropped (`main`'s `useStaleSafeAsync`).
    latest: Signal<u64>,
}

pub(crate) fn use_session() -> Session {
    Session {
        mode: use_signal(|| std::mem::take(&mut *ASKED.write())),
        file: use_signal(|| None),
        input: use_signal(String::new),
        latest: use_signal(|| 0),
    }
}

impl Session {
    pub(crate) fn mode(&self) -> Mode {
        self.mode.cloned()
    }

    pub(crate) fn file(&self) -> Option<Rc<Encoded>> {
        self.file.cloned()
    }

    pub(crate) fn input(&self) -> String {
        self.input.cloned()
    }

    pub(crate) fn switch(&mut self, mode: Mode) {
        self.mode.set(mode);
    }

    /// The text of the decode box, as typed.
    pub(crate) fn type_into(&mut self, text: String) {
        self.input.set(text);
    }

    /// Takes the first of the files picked or dropped, `main`'s
    /// `handleFileUpload`. A file that cannot be read is a toast, and what was
    /// shown stays.
    pub(crate) fn add(&mut self, files: &[FileRef]) {
        let Some(file) = files.first() else { return };
        // A file that is refused is the latest asked for too: one still being
        // read must not replace what the visitor has since turned away from.
        let ticket = self.next_ticket();
        if !can_read(file.size()) {
            toast::error("Failed to read file");
            return;
        }
        let (mut session, file) = (*self, file.clone());
        // From the body's own scope, which outlives the upload area that the
        // file's result replaces.
        spawn(async move {
            let read = file.read().await;
            session.arrived(ticket, &file.name(), &file.mime_type(), read);
        });
    }

    /// A file has been read, or could not be. One that is not the latest asked
    /// for is dropped. The mode stays as the visitor has it: a file is added
    /// from the encode mode, and the visitor may have moved to decode since.
    pub(crate) fn arrived(
        &mut self,
        ticket: u64,
        name: &str,
        file_type: &str,
        read: Result<Vec<u8>, platform::Error>,
    ) {
        if !self.is_latest(ticket) {
            return;
        }
        match read {
            Ok(bytes) => {
                self.file
                    .set(Some(Rc::new(encode_file(name, file_type, &bytes))));
            }
            Err(error) => {
                warn!("a file could not be read: {error}");
                toast::error("Failed to read file");
            }
        }
    }

    /// Download, `main`'s `handleDownload`: the file the pasted URI decodes to,
    /// and a toast that says how it went.
    pub(crate) fn download(&self) {
        let saved = |bytes: &[u8], mime_type: &str, name: &str| {
            platform::download::save_bytes(bytes, mime_type, name)
                .inspect_err(|error| warn!("a file could not be saved: {error}"))
                .is_ok()
        };
        match download_with(&self.input.peek(), saved) {
            Download::Nothing => {}
            Download::Saved(name) => toast::success(format!("Downloaded {name}")),
            Download::Failed => toast::error("Failed to download file"),
        }
    }

    fn is_latest(&self, ticket: u64) -> bool {
        *self.latest.peek() == ticket
    }

    /// Asks for the next file, which makes every earlier one stale.
    fn next_ticket(&mut self) -> u64 {
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        ticket
    }
}

#[cfg(test)]
mod tests;
