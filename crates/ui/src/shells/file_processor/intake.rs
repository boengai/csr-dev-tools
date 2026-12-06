//! The file a person adds, and the stale-safe read that makes it the image
//! shown (`main`'s `handleFiles` with `useStaleSafeAsync`): which files are
//! taken, the toast for one that is not, and the file read and decoded. Both
//! outputs of the single mode build on it.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::file::FileRef;
use platform::object_url::ObjectUrl;

use super::accept;
use super::props::Source;
use crate::primitives::toast;

/// How a file that the browser cannot decode is treated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decoding {
    /// It is a toast, and what is shown stays: `main`'s derived modes decode
    /// when the file is added.
    Required,
    /// It is shown without an image, and a run says why it fails: `main`'s
    /// single mode decodes in the Tool's run.
    Lenient,
    /// It is a toast, as with `Required`, and the Tool is handed the decoded
    /// image: `main`'s `assets` mode decodes once when the file is added, and
    /// the Tool draws it to many sizes.
    Held,
}

/// The most a file may hold to be read in a mode that limits it. The whole file
/// is in memory while it is decoded, and more than once, so a file past this
/// is refused instead of taking the page with it.
pub(super) const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;

/// Why a file past [`MAX_FILE_BYTES`] has no result.
pub(super) const TOO_LARGE: &str = "Image is too large to process";

/// The image added, and what makes a file asked for stale.
#[derive(Clone, Copy)]
pub(super) struct Intake {
    source: Signal<Option<Rc<Source>>>,
    /// Counts the files asked for, so that a file read after a newer one, or
    /// after the dialog closed, is dropped (`main`'s `useStaleSafeAsync`).
    latest: Signal<u64>,
    accept: &'static str,
    reject_label: &'static str,
    decoding: Decoding,
    /// The most bytes of a file taken, where a mode limits it.
    limit: Option<u64>,
}

/// A Tool's intake. It starts with no image.
pub(super) fn use_intake(
    accept: &'static str,
    reject_label: &'static str,
    decoding: Decoding,
) -> Intake {
    Intake {
        source: use_signal(|| None),
        latest: use_signal(|| 0),
        accept,
        reject_label,
        decoding,
        limit: None,
    }
}

impl Intake {
    /// The intake that takes no file of more than `bytes`.
    #[must_use]
    pub(super) fn limited(mut self, bytes: u64) -> Self {
        self.limit = Some(bytes);
        self
    }

    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.source.cloned()
    }

    /// Makes `source` the one shown, or none the upload area.
    pub(super) fn set(&mut self, source: Option<Source>) {
        self.source.set(source.map(Rc::new));
    }

    /// Takes the first of the files picked or dropped. `shown` gets the image
    /// when it has been read, unless a newer file has been asked for by then.
    pub(super) fn add(&mut self, files: &[FileRef], shown: impl FnOnce(Source) + 'static) {
        let Some(file) = files.first() else { return };
        let mime_type = file.mime_type();
        let Some(ticket) = self.ask(&file.name(), &mime_type, file.size()) else {
            return;
        };
        let (mut intake, file, decoding) = (*self, file.clone(), self.decoding);
        // From the shell's own scope, so it outlives the upload area that
        // is replaced by the work area when the image arrives.
        spawn(async move {
            let read = read(&file, mime_type, decoding, || intake.is_latest(ticket)).await;
            intake.arrived(ticket, read, shown);
        });
    }

    /// Whether a file of this name, type and size is one to read, and its ticket
    /// if so. One the Tool does not `accept` is a toast, because reading a file
    /// is an action, and so is one past the limit, which is never read. Either
    /// leaves what is shown as it was.
    pub(super) fn ask(&mut self, name: &str, mime_type: &str, size: u64) -> Option<u64> {
        if !accept::matches(self.accept, name, mime_type) {
            toast::error(self.reject_label);
            return None;
        }
        if self.limit.is_some_and(|limit| size > limit) {
            toast::error(TOO_LARGE);
            return None;
        }
        Some(self.next_ticket())
    }

    /// An image has been read, or could not be. One that is not the latest
    /// asked for is dropped, and a preview URL with it.
    pub(super) fn arrived(
        &mut self,
        ticket: u64,
        read: Option<Source>,
        shown: impl FnOnce(Source),
    ) {
        if !self.is_latest(ticket) {
            return;
        }
        match read {
            Some(source) => shown(source),
            // Reading the file failed, as `main`'s decode does: a toast, and
            // the upload area stays.
            None => toast::error(self.reject_label),
        }
    }

    /// Whether no file has been asked for since this one.
    fn is_latest(&self, ticket: u64) -> bool {
        *self.latest.peek() == ticket
    }

    /// Asks for the next file, which makes every earlier one stale.
    pub(super) fn next_ticket(&mut self) -> u64 {
        let ticket = *self.latest.peek() + 1;
        self.latest.set(ticket);
        ticket
    }
}

/// Reads the file and decodes it, for its size and to know that the browser can
/// show it. `None` when it cannot be read, and, if `decoding` requires it, when
/// it is not an image; and when `wanted` says, after each wait, that a newer
/// file has made this one stale: the work that is left is not done.
async fn read(
    file: &FileRef,
    mime_type: String,
    decoding: Decoding,
    wanted: impl Fn() -> bool,
) -> Option<Source> {
    let bytes = file
        .read()
        .await
        .inspect_err(|error| warn!("a file could not be read: {error}"))
        .ok()?;
    if !wanted() {
        return None;
    }
    let image = platform::image::decode(&bytes, &mime_type)
        .await
        .inspect_err(|error| warn!("an image could not be decoded: {error}"))
        .ok();
    if !wanted() || (image.is_none() && decoding != Decoding::Lenient) {
        return None;
    }
    let url = ObjectUrl::new(&bytes, &mime_type)
        .inspect_err(|error| warn!("an image has no preview URL: {error}"))
        .ok();
    let size = image
        .as_ref()
        .map_or((0, 0), |image| (image.width(), image.height()));
    let source = Source::new(
        file.name(),
        file.size(),
        mime_type,
        Rc::from(bytes),
        size,
        url,
    );
    // Only a Tool that draws the image itself is handed it: the decoded image
    // is held until another file replaces it or the dialog closes.
    Some(match image {
        Some(image) if decoding != Decoding::Required => source.with_image(image),
        _ => source,
    })
}
