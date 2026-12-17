//! Background Remover, `main`'s `src/components/feature/image/BackgroundRemover/`:
//! an image added, its background removed by `MODNet` in a worker
//! (`worker-bg-removal`), and the cut-out shown beside it, transparent or over a
//! colour, to download as a PNG. It saves nothing: files are never saved.
//!
//! The model is this app's own file, served under a hash of its bytes
//! (ADR-0033, amendment of 2026-11-29): no other site is asked for it. The
//! worker keeps it in Cache Storage under that URL.
//!
//! # Differences from `main`
//!
//! - an image of more than 2^26 pixels is refused, as by the other image Tools;
//! - an image too large for the browser's canvas is an error, where `main` can
//!   make a blank result;
//! - an image wider than about 6:1 reaches the model scaled down, so its mask
//!   differs;
//! - a background chosen while the model runs waits for that run, where `main`
//!   starts a second one;
//! - a file of more than 64 MiB is refused where it is picked, where `main` reads
//!   it whole;
//! - choosing another image, or closing the dialog, stops a removal still under
//!   way by terminating the worker, where `main` finishes it first, and the next
//!   image waits behind it;
//! - a model download that gets no bytes for 30 seconds, or takes more than 5
//!   minutes, ends with a reason in the status slot and how to retry, where `main`
//!   waits for it for good.
//!
//! As on `main`, nothing shows how far the model's download is: `main` has the
//! bar, and never hands it a percentage.

mod kept;
mod panes;
mod remove;

use dioxus::prelude::*;
use logic_background_remover::{
    Background, DOWNLOAD_NAME, INITIAL_COLOUR, MAX_FILE_BYTES, NOT_AN_IMAGE,
};
use registry::ToolKey;
use ui::entry::{FileProcessor, ToolEntry, ToolView};
use ui::shells::file_processor::{FileOutput, FileProps, Source};

use self::panes::{draw_controls, draw_result, draw_source};
use self::remove::make;

/// `MODNet`'s fp32 model, `assets/modnet.onnx`, which the tests hold to its pin.
static MODEL: Asset = asset!("/assets/modnet.onnx");

/// Its licence, served beside it under its own name. No code reads this URL, so
/// it is `#[used]`, which keeps the file in the build.
#[used]
static MODEL_LICENCE: Asset = asset!(
    "/assets/LICENSES/modnet.LICENSE.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

pub static ENTRY: ToolEntry<FileProcessor> = ui::tool_entry!(
    BackgroundRemover,
    extern "background_remover" fn BackgroundRemoverEntry() -> ToolView<FileProcessor>
);

/// The controls bag, `main`'s `BgControls`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Controls {
    pub(crate) background: Background,
    /// The colour control's `#rrggbb`, which `Custom` draws.
    pub(crate) colour: String,
}

impl Controls {
    /// What each file starts with, `main`'s `INITIAL_CONTROLS`.
    pub(crate) fn initial() -> Self {
        Self {
            background: Background::default(),
            colour: INITIAL_COLOUR.to_owned(),
        }
    }
}

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn BackgroundRemoverEntry((): ()) -> ToolView<FileProcessor> {
    ToolView::file_processor_file_limited(
        FileProps {
            title: ToolKey::BackgroundRemover.tool().name.to_owned(),
            description: Some(ToolKey::BackgroundRemover.tool().description.to_owned()),
            trigger_label: "Remove Background",
            upload_label: "Select image to remove background",
            noun: "image",
            accept: "image/png,image/jpeg,image/webp",
            reject_label: NOT_AN_IMAGE,
            // The reasons are `remove::shown`'s, which is `main`'s `errorLabel` for every
            // one but a model that could not be loaded.
            error_label: None,
            initial: Controls::initial(),
            debounce: None,
            controls: draw_controls,
            source: draw_source,
            process: make,
            result: draw_result,
            download_name: name,
        },
        MAX_FILE_BYTES,
    )
}

fn name(_: &FileOutput, _: &Source, _: &Controls) -> String {
    DOWNLOAD_NAME.to_owned()
}

#[cfg(test)]
mod tests;
