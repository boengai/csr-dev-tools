//! What a Tool may hand back. `main` bounds nothing, but its Tools make a
//! fixed set (the most is Splash Screen's 60 files), so a result of many more
//! is one that went wrong, and the shell holds each file, a URL of it and the
//! ZIP at once.

use dioxus::logger::tracing::warn;

use super::output::AssetsOutput;

/// The most files of one result.
pub(super) const MAX_ASSETS: usize = 128;
/// The most blocks of text of one result.
pub(super) const MAX_TEXTS: usize = 16;
/// The most bytes of one result, files and text.
pub(super) const MAX_BYTES: usize = 256 * 1024 * 1024;

/// `main`'s `errorFallback`: what a result that is refused says.
pub(super) const DEFAULT_ERROR: &str = "Could not process this file";

/// `output` as it is, or the reason it is not shown. A result past a limit is
/// shown as none and never half of it.
pub(super) fn within(output: &AssetsOutput) -> Result<(), String> {
    let assets: usize = output.groups.iter().map(|group| group.assets.len()).sum();
    let bytes = output
        .groups
        .iter()
        .flat_map(|group| &group.assets)
        .map(|asset| asset.bytes.len())
        .chain(output.texts.iter().map(|text| text.block.value.len()))
        .fold(0_usize, usize::saturating_add);
    if assets > MAX_ASSETS || output.texts.len() > MAX_TEXTS || bytes > MAX_BYTES {
        warn!(
            "a result of {assets} files, {} texts and {bytes} bytes is refused",
            output.texts.len()
        );
        return Err(DEFAULT_ERROR.to_owned());
    }
    Ok(())
}
