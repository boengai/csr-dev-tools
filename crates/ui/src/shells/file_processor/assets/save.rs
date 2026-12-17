//! What saves the files: a card's own, and the ZIP of all of them.

use dioxus::logger::tracing::warn;

use super::made::Made;
use super::output::Asset;
use crate::primitives::toast;
use crate::shells::file_processor::ZipFiles;
use crate::shells::file_processor::batch;
use crate::shells::file_processor::batch::names::safe;

/// Saves one file under its name, `main`'s `downloadBlob`. The name is made
/// safe as a file name first.
pub(super) fn save_one(asset: &Asset) {
    let name = safe(&asset.name);
    if let Err(error) = platform::download::save_bytes(&asset.bytes, &asset.mime_type, &name) {
        warn!("{name} could not be saved: {error}");
        toast::error(format!("Failed to download {name}"));
    }
}

/// Zips every file and text that has a path and saves the archive, `main`'s
/// `handleDownloadZip`. The entries are the files' own bytes, so a ZIP costs the
/// archive and no copy of them.
pub(super) fn save_zip(made: &Made, zip: ZipFiles, prefix: &str) {
    let entries = made.zip_entries();
    let entries: Vec<(&str, &[u8])> = (entries.iter())
        .map(|(path, bytes)| (path.as_str(), *bytes))
        .collect();
    batch::save::save_zip(&entries, zip, prefix);
}
