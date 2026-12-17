//! The file a Tool made of one image, and what the shell keeps of it.

use dioxus::logger::tracing::warn;
use platform::object_url::ObjectUrl;

/// The file a Tool made, `main`'s `FileProcessorOutput`: the `Blob` and its size
/// in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchOutput {
    pub mime_type: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// A file the Tool made, with the name it is saved under and the URL the page
/// shows it from. The URL is revoked when this is dropped.
pub(super) struct Made {
    name: String,
    output: BatchOutput,
    url: Option<ObjectUrl>,
}

impl Made {
    pub(super) fn new(name: String, output: BatchOutput) -> Self {
        let url = ObjectUrl::new(&output.bytes, &output.mime_type)
            .inspect_err(|error| warn!("a result has no preview URL: {error}"))
            .ok();
        Self { name, output, url }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn output(&self) -> &BatchOutput {
        &self.output
    }

    pub(super) fn url(&self) -> Option<&str> {
        self.url.as_ref().map(ObjectUrl::as_str)
    }
}
