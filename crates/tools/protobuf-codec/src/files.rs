//! What the open dialog does with files: the one uploaded, and the result
//! downloaded.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::file::FileRef;
use ui::primitives::toast;

use crate::codec::{Outcome, download};
use crate::session;
use crate::state::State;
use crate::upload::read_upload;

impl State {
    /// Takes the first file picked, `main`'s `handleUpload`. The read is
    /// wanted until a later upload, typing in the source, or the dialog
    /// closing: a read that is not wanted when it ends does nothing.
    pub(crate) fn upload(&self, files: Vec<FileRef>) {
        let Some(file) = files.into_iter().next() else {
            return;
        };
        let ticket = session::supersede_reads();
        let mut state = *self;
        spawn(async move {
            let bytes = file.read().await;
            state.landed(ticket, &file.name(), bytes);
        });
    }

    /// A file read ended. A file that cannot be read is a toast.
    pub(crate) fn landed<E: std::fmt::Display>(
        &mut self,
        ticket: u64,
        name: &str,
        bytes: Result<Vec<u8>, E>,
    ) {
        if !session::is_wanted(ticket) {
            return;
        }
        match bytes {
            Ok(bytes) => self.uploaded(name, &bytes),
            Err(error) => {
                warn!("a file could not be read: {error}");
                toast::error("Failed to read file");
            }
        }
    }

    /// The file read, applied to the schema, message type and format as they
    /// are now: what it says of the format replaces the one picked.
    pub(crate) fn uploaded(&mut self, name: &str, bytes: &[u8]) {
        let action = self.action;
        let read = read_upload(action, name, bytes);
        self.save(|fields| {
            let fields = fields.with_source(action, read.source);
            match read.format {
                Some(format) => fields.with_format(action, format),
                None => fields,
            }
        });
        self.run_now();
        if let Some(notice) = read.notice {
            toast::success(notice);
        }
    }

    /// Download, `main`'s `handleDownload`: the result, and a toast that says
    /// how it went.
    pub(crate) fn download(&self) {
        let Outcome::Done(result) = self.outcome.peek().clone() else {
            return;
        };
        if !self.is_current() {
            return;
        }
        let fields = self.fields.get();
        let stamp = platform::date::now().unwrap_or_default();
        let file = download(
            self.action,
            &result,
            &self.message_type(),
            fields.format(self.action),
            stamp,
        );
        match platform::download::save_bytes(&file.bytes, file.mime_type, &file.name) {
            Ok(()) => toast::success(format!("Downloaded {}", file.name)),
            Err(error) => {
                warn!("a file could not be saved: {error}");
                toast::error("Failed to download file");
            }
        }
    }
}
