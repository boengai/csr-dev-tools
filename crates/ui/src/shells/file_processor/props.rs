//! What a File Processor Tool hands its shell, and the file it is handed back.

use std::rc::Rc;

use dioxus::prelude::*;
use platform::image::Image;
use platform::object_url::ObjectUrl;

/// The image a person added, read and decoded: `main`'s `source` and `image`
/// of the render context a Tool's `renderSource` gets. It lives until another
/// file replaces it or the dialog closes, and its preview URL is revoked then.
pub struct Source {
    name: String,
    size: u64,
    mime_type: String,
    bytes: Rc<[u8]>,
    width: u32,
    height: u32,
    url: Option<ObjectUrl>,
    image: Option<Image>,
}

impl Source {
    /// A file read and decoded: the shell makes these from what a person adds,
    /// and a Tool's tests make them to run the Tool on.
    pub fn new(
        name: String,
        size: u64,
        mime_type: String,
        bytes: Rc<[u8]>,
        (width, height): (u32, u32),
        url: Option<ObjectUrl>,
    ) -> Self {
        Self {
            name,
            size,
            mime_type,
            bytes,
            width,
            height,
            url,
            image: None,
        }
    }

    /// The source with the decoded image the shell holds for the Tool, so that
    /// a run draws it without decoding the file again.
    #[must_use]
    pub fn with_image(mut self, image: Image) -> Self {
        self.image = Some(image);
        self
    }

    /// The file's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The file's size in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The file's type (`image/png`).
    pub fn mime_type(&self) -> &str {
        &self.mime_type
    }

    /// The file's bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The image's own width in pixels, `main`'s `naturalWidth`.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The image's own height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The decoded image. `None` for a file the browser could not decode, which a
    /// Tool of the `file` output is still handed (its run says why it fails).
    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }

    /// A URL the page can show the image from, `main`'s `sourceUrl`. `None`
    /// when the browser would not make one.
    pub fn preview_url(&self) -> Option<&str> {
        self.url.as_ref().map(ObjectUrl::as_str)
    }
}

/// One `text` output block, `main`'s `{ label, details, value }`: a label with
/// a Copy for the value, and the value in a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBlock {
    /// Names the block, and its Copy ("Copy Data URI to clipboard").
    pub label: &'static str,
    /// Said beside the label ("2.7 KB").
    pub details: Option<String>,
    pub value: String,
}

impl TextBlock {
    pub fn new(label: &'static str, value: String) -> Self {
        Self {
            label,
            details: None,
            value,
        }
    }

    /// The block with `details` beside its label.
    #[must_use]
    pub fn with_details(mut self, details: String) -> Self {
        self.details = Some(details);
        self
    }
}

/// Draws the added image in the input pane, `main`'s `renderSource`.
pub type DrawSource = fn(&Source) -> Element;

/// Makes the blocks of an added image, or says why it can not, `main`'s
/// `process` of a `text` output. The reason shows in the status slot, never in
/// a toast.
pub type Process = fn(&Source) -> Result<Vec<TextBlock>, String>;

/// What a File Processor Tool hands its shell, for one file in and a `text`
/// output out.
#[derive(Clone)]
pub struct FileProcessorProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// The upload area's button.
    pub upload_label: &'static str,
    /// What the file is called ("image"): "Drop an image here", "Choose
    /// another image".
    pub noun: &'static str,
    /// The `accept` of the picker, which a drop is held to as well.
    pub accept: &'static str,
    /// The toast for a file that is not `accept`ed or cannot be read.
    pub reject_label: &'static str,
    /// The output's empty state, phrased as an instruction.
    pub placeholder: &'static str,
    pub source: DrawSource,
    pub process: Process,
}

/// Two Tools never share a `process`, so its address tells them apart.
impl PartialEq for FileProcessorProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.process, other.process)
            && std::ptr::fn_addr_eq(self.source, other.source)
            && (&self.title, &self.description) == (&other.title, &other.description)
            && (self.trigger_label, self.upload_label, self.noun)
                == (other.trigger_label, other.upload_label, other.noun)
            && (self.accept, self.reject_label, self.placeholder)
                == (other.accept, other.reject_label, other.placeholder)
    }
}
