//! What saves the results: a Download for one, and a ZIP of all of them.

use dioxus::logger::tracing::warn;
use dioxus::prelude::ReadableExt;

use super::Controls;
use super::ZipFiles;
use super::made::Made;
use super::names::zip_name;
use super::state::BatchRun;
use crate::primitives::toast;

/// Saves one result under its name, `main`'s `downloadBlob`.
pub(super) fn save_one(made: &Made) {
    let (name, output) = (made.name(), made.output());
    if let Err(error) = platform::download::save_bytes(&output.bytes, &output.mime_type, name) {
        warn!("{name} could not be saved: {error}");
        toast::error(format!("Failed to download {name}"));
    }
}

impl<C: Controls> BatchRun<C> {
    /// Zips every result that was made and saves the archive, `main`'s
    /// `handleDownloadAll`. The entries are the results' own bytes, so a ZIP
    /// costs the archive and no copy of them.
    pub(super) fn download_all(self) {
        let s = self.s();
        let results = s.results.peek().clone();
        let made: Vec<_> = results.iter().filter_map(|file| file.made()).collect();
        let entries: Vec<(&str, &[u8])> = made
            .iter()
            .map(|made| (made.name(), made.output().bytes.as_slice()))
            .collect();
        save_zip(&entries, s.hooks.zip, s.hooks.zip_prefix);
    }
}

/// Zips `entries` with the Tool's archive and saves it as
/// `csr-dev-tools_<prefix>_<time>.zip`; a failure to make or save it is a toast,
/// not a panic.
pub(in crate::shells::file_processor) fn save_zip(
    entries: &[(&str, &[u8])],
    zip: ZipFiles,
    prefix: &str,
) {
    let now = platform::date::now().unwrap_or_default();
    let name = zip_name(prefix, now);
    let saved = zip(entries, now).and_then(|zip| {
        platform::download::save_bytes(&zip, "application/zip", &name)
            .map_err(|error| error.to_string())
    });
    if let Err(error) = saved {
        warn!("{name} could not be saved: {error}");
        toast::error(format!("Failed to create {name}"));
    }
}
