//! A file in the queue: a handle to it, what is known of it at once, and what is
//! learned when it has been read.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use platform::file::FileRef;
use platform::object_url::ObjectUrl;

/// The bytes of a file, when they have been read.
pub(super) type Reading = Pin<Box<dyn Future<Output = Result<Vec<u8>, platform::Error>>>>;

/// Where a queued file's bytes come from: its handle, or a stand-in under test,
/// since no file can be made without a browser.
pub(super) trait Reader {
    /// Reads the whole file. The browser starts reading when this is called.
    fn read(&self) -> Reading;
}

impl Reader for FileRef {
    fn read(&self) -> Reading {
        Box::pin(FileRef::read(self))
    }
}

/// A file picked or dropped, not yet in the queue.
pub(super) struct Candidate {
    pub(super) reader: Rc<dyn Reader>,
    pub(super) name: String,
    pub(super) size: u64,
    pub(super) mime_type: String,
}

impl Candidate {
    pub(super) fn from_file(file: &FileRef) -> Self {
        Self {
            reader: Rc::new(file.clone()),
            name: file.name(),
            size: file.size(),
            mime_type: file.mime_type(),
        }
    }
}

/// A file in the queue, `main`'s `FileProcessorItem`. The handle holds no bytes:
/// they are read when the file is scanned, previewed or processed, one file at
/// a time.
#[derive(Clone)]
pub(super) struct Item {
    pub(super) id: u64,
    pub(super) reader: Rc<dyn Reader>,
    pub(super) name: String,
    pub(super) size: u64,
    pub(super) mime_type: String,
    /// The image's own size, once it has been read: `main`'s `width` and
    /// `height`, which stay 0 for a file the browser cannot decode.
    pub(super) dims: Option<(u32, u32)>,
    /// The image, for the row and for the original beside a result. Revoked when
    /// the file leaves the queue.
    pub(super) thumb: Option<Rc<ObjectUrl>>,
}

impl Item {
    pub(super) fn new(id: u64, candidate: Candidate) -> Self {
        let Candidate {
            reader,
            name,
            size,
            mime_type,
        } = candidate;
        Self {
            id,
            reader,
            name,
            size,
            mime_type,
            dims: None,
            thumb: None,
        }
    }

    pub(super) fn width(&self) -> u32 {
        self.dims.map_or(0, |(width, _)| width)
    }

    pub(super) fn height(&self) -> u32 {
        self.dims.map_or(0, |(_, height)| height)
    }

    pub(super) fn url(&self) -> Option<&str> {
        self.thumb.as_deref().map(ObjectUrl::as_str)
    }
}
