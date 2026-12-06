//! What a Tool makes of an image in the `assets` output: `main`'s
//! `FileProcessorAssetsResult`. Groups of files, each a card that downloads
//! it, and text that can be copied, such as the tags that name the files.

use crate::shells::file_processor::TextBlock;

/// One file of an `assets` result, `main`'s `FileProcessorAsset`: a card that
/// downloads it, and an entry of the ZIP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    /// The name its card saves it under.
    pub name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
    /// The first line under its thumbnail: "32x32", or a device.
    pub caption: String,
    /// Further lines under the caption: `["1170x2532", "portrait"]`.
    pub details: Vec<String>,
    /// Its path in the ZIP (`icons/maskable/x.png`); its name if there is none.
    pub zip_path: Option<String>,
}

impl Asset {
    pub fn new(name: String, mime_type: String, bytes: Vec<u8>, caption: String) -> Self {
        Self {
            name,
            mime_type,
            bytes,
            caption,
            details: Vec::new(),
            zip_path: None,
        }
    }

    /// The asset with these lines under its caption.
    #[must_use]
    pub fn with_details(mut self, details: Vec<String>) -> Self {
        self.details = details;
        self
    }

    /// The asset with this path in the ZIP.
    #[must_use]
    pub fn with_zip_path(mut self, path: String) -> Self {
        self.zip_path = Some(path);
        self
    }
}

/// A titled set of assets, `main`'s `FileProcessorAssetGroup`. One group is a
/// plain grid; several are tabs, and a group with no asset is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetGroup {
    pub label: &'static str,
    pub assets: Vec<Asset>,
}

/// A block of text beside the assets, `main`'s `FileProcessorTextOutput`: with
/// Copy in its label, and, with a `zip_path`, also an entry of the ZIP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetText {
    pub block: TextBlock,
    pub zip_path: Option<String>,
}

impl AssetText {
    pub fn new(block: TextBlock) -> Self {
        Self {
            block,
            zip_path: None,
        }
    }

    /// The text with this path in the ZIP.
    #[must_use]
    pub fn with_zip_path(mut self, path: String) -> Self {
        self.zip_path = Some(path);
        self
    }
}

/// What a Tool makes of one image, `main`'s `FileProcessorAssetsResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetsOutput {
    pub groups: Vec<AssetGroup>,
    pub texts: Vec<AssetText>,
}
