//! The `assets` output of the single mode, `main`'s `DerivedFileProcessor` with
//! `output="assets"`: one image in, many files out. A card for each file
//! downloads it, Download ZIP sits at the bottom of the output, and copyable
//! text, such as the tags that name the files, sits beside the cards. Favicon
//! Generator and Splash Screen Generator are its Tools.
//!
//! The Tool draws the controls and the image's preview and makes the files; the
//! shell owns the controls and their reset, the run on add and on a change (or
//! the Process button, for work that is slow on purpose, with its key and its
//! progress), the stale-safe run, the thumbnails, the downloads and the ZIP, and
//! the status slot.
//!
//! What a hostile pick must not do:
//! - **Be read in full.** A file of more than 128 MiB is a toast and is never
//!   read. One the browser cannot decode is a toast too, and the upload area
//!   stays; the Tool is only ever handed an image that decoded.
//! - **Make an endless result.** A result of more than 128 files, 16 texts or
//!   256 MiB is refused whole and says what `main` says of a failed run
//!   ([`limits`]); its files are never shown by halves.
//! - **Name a path.** A file's name and its path in the ZIP are made safe, and a
//!   path that is taken is numbered, before they are saved ([`made`], [`save`]).

mod cards;
mod limits;
mod made;
mod output;
mod progress;
mod run;
mod save;
mod view;

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

pub use self::output::{Asset, AssetGroup, AssetText, AssetsOutput};
pub use self::progress::Progress;
use self::run::use_assets_run;
use self::view::work;
use super::batch::ZipFiles;
use super::file::{Controls, DrawControls};
use super::props::{DrawSource, Source};
use crate::entry::{FileProcessor, ToolView};
use crate::frame::tool_frame::ToolFrame;
use crate::shells::generator::Making;

/// Makes the files of an image under the controls, or says why it can not,
/// `main`'s `process`. The image has been decoded when it is added, and the
/// source holds it ([`Source::image`]). The Tool says how far it has got with
/// [`Progress::report`].
pub type ProcessAssets<C> = fn(Rc<Source>, C, Progress) -> Making<AssetsOutput>;

/// What a File Processor Tool hands its shell, for one file in and an `assets`
/// output out: `main`'s `FileProcessorAssetsProps`.
#[derive(Clone)]
pub struct AssetsProps<C: Controls> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// The upload area's button.
    pub upload_label: &'static str,
    /// What the file is called ("image").
    pub noun: &'static str,
    /// The `accept` of the picker.
    pub accept: &'static str,
    /// What a picked or dropped file is held to, `main`'s `validate`, as an
    /// `accept` list. `None` is `accept`: Favicon Generator's picker offers four
    /// types, and it takes a drop of any image (`image/*`, ADR-0016).
    pub validate: Option<&'static str>,
    /// The toast for a file that is not taken, or that the browser cannot decode.
    pub reject_label: &'static str,
    /// What the status slot says when a run fails, instead of the Tool's
    /// reason: `main`'s `errorLabel`.
    pub error_label: Option<&'static str>,
    /// Shown while a run is awaited, on the Process button or in the output:
    /// "Generating…".
    pub pending_label: &'static str,
    /// The output's empty state, phrased as an instruction.
    pub placeholder: &'static str,
    /// The Process button, `main`'s `actionLabel`: for work that is slow on
    /// purpose, the Tool runs only when it is pressed (or ⌘/Ctrl+Enter), and a
    /// change to the controls waits for the next press. `None` runs when a file
    /// is added and on every change.
    pub action_label: Option<&'static str>,
    /// The stem of the ZIP's name: `csr-dev-tools_<prefix>_<time>.zip`.
    pub zip_prefix: &'static str,
    /// The controls at first, and after the dialog closes. A Tool with none
    /// gives `()`.
    pub initial: C,
    /// Draws the controls above the status slot; `None` for a Tool with none.
    pub controls: Option<DrawControls<C>>,
    /// Draws the added image in the input pane, and reads the controls for a
    /// live preview with `use_file_controls`.
    pub source: DrawSource,
    pub process: ProcessAssets<C>,
    /// A Tool hands the shell `logic-zip`'s `zip_store`, which `ui` may not
    /// depend on.
    pub zip: ZipFiles,
}

/// Whether two optional drawing functions are the same one.
fn same_controls<C>(one: Option<DrawControls<C>>, other: Option<DrawControls<C>>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => std::ptr::fn_addr_eq(one, other),
        (None, None) => true,
        _ => false,
    }
}

impl<C: Controls> AssetsProps<C> {
    /// Every fixed word the Tool says, to tell two Tools apart.
    fn words(&self) -> [&'static str; 8] {
        [
            self.trigger_label,
            self.upload_label,
            self.noun,
            self.accept,
            self.reject_label,
            self.pending_label,
            self.placeholder,
            self.zip_prefix,
        ]
    }
}

/// Two Tools never share a `process`, so its address tells them apart.
impl<C: Controls> PartialEq for AssetsProps<C> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.process, other.process)
            && std::ptr::fn_addr_eq(self.source, other.source)
            && std::ptr::fn_addr_eq(self.zip, other.zip)
            && same_controls(self.controls, other.controls)
            && self.words() == other.words()
            && (&self.title, &self.description, &self.initial)
                == (&other.title, &other.description, &other.initial)
            && (self.validate, self.error_label, self.action_label)
                == (other.validate, other.error_label, other.action_label)
    }
}

impl ToolView<FileProcessor> {
    /// A File Processor Tool's view for one file in and many files out:
    /// Favicon Generator, Splash Screen Generator. The Tool saves nothing.
    /// Opening shows the upload area; adding a file decodes it and runs the Tool
    /// at once, and each change to its controls runs it again, or the Process
    /// button does; closing drops the file and restores the controls.
    pub fn file_processor_assets<C: Controls>(tool: AssetsProps<C>) -> Self {
        Self::new(rsx! {
            AssetsShell::<C> { tool }
        })
    }
}

#[derive(Props, Clone, PartialEq)]
struct ShellProps<C: Controls> {
    tool: AssetsProps<C>,
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn AssetsShell<C: Controls>(props: ShellProps<C>) -> Element {
    let tool = props.tool;
    let mut run = use_assets_run(&tool);
    let add = use_callback(move |files: Vec<FileRef>| run.add(&files));
    let press = use_callback(move |()| run.press());
    rsx! {
        ToolFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            triggers: vec![tool.trigger_label],
            on_reset: move |()| run.reset(),
            {work(&tool, &run, add, press)}
        }
    }
}

#[cfg(test)]
mod tests;
