//! Files a person picked or dropped: the ones a file input's `change` event
//! or an element's `drop` event holds, and their bytes. They are opaque
//! (ADR-0035 §8), so `ui` and Tools never name the browser's `File` or
//! Dioxus's `FileData`.

use dioxus::events::{DragEvent, FormEvent};
use dioxus::html::{FileData, HasFileData};

use crate::Error;

/// A file the browser holds: its name, size and type are known at once, and its
/// bytes are read when asked for. Cloning it clones the handle. There is no
/// `PartialEq`: Dioxus compares a file by name, size, time and path, so two files
/// of different bytes could be equal.
#[derive(Clone, Debug)]
pub struct FileRef {
    file: FileData,
}

impl FileRef {
    /// The files a file input holds after a `change` event, in the order picked.
    pub fn from_change(event: &FormEvent) -> Vec<Self> {
        event.files().into_iter().map(Self::new).collect()
    }

    /// The files dropped in a `drop` event, in the order dropped. A drop of
    /// something that is not a file holds none.
    pub fn from_drop(event: &DragEvent) -> Vec<Self> {
        event.files().into_iter().map(Self::new).collect()
    }

    fn new(file: FileData) -> Self {
        Self { file }
    }

    /// The browser's own `File`, the one thing the handle holds.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_file(&self) -> Option<&web_sys::File> {
        self.file.inner().downcast_ref::<web_sys::File>()
    }

    /// The file's name (`File.name`), with no folder.
    pub fn name(&self) -> String {
        self.file.name()
    }

    /// The file's size in bytes.
    pub fn size(&self) -> u64 {
        self.file.size()
    }

    /// The type the browser gives the file (`File.type`): `image/png`, or empty
    /// when it knows none.
    pub fn mime_type(&self) -> String {
        self.file.content_type().unwrap_or_default()
    }

    /// The file's bytes (`Blob.arrayBuffer()`). The browser failing to read it is
    /// [`Error::Browser`]; the host is [`Error::Unsupported`].
    ///
    /// The browser starts reading when this is called, not when the future is
    /// first polled, and holds the bytes until it is: a caller with several files
    /// calls `read` for one at a time, to hold one file's bytes and not all of them.
    pub fn read(&self) -> impl Future<Output = Result<Vec<u8>, Error>> + use<> {
        #[cfg(target_arch = "wasm32")]
        {
            // Settling now, so a failure is handled even if the future is
            // dropped unpolled.
            let settling = self
                .web_file()
                .map(|file| crate::promise::settle(&file.array_buffer()));
            async move {
                let buffer = settling
                    .ok_or(Error::Unsupported)?
                    .await
                    .map_err(Error::thrown("Blob.arrayBuffer"))?;
                Ok(js_sys::Uint8Array::new(&buffer).to_vec())
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::future::ready(Err(Error::Unsupported))
        }
    }
}
