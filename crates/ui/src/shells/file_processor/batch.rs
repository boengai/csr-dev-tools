//! The batch mode of the File Processor shell, `main`'s `BatchFileProcessor`
//! (`multiple`): many files in, one file out for each, and a ZIP of them. A
//! queue with a live preview of one file, a Process button, then a result for
//! each file with a Download of it, and a Download ZIP. A file that fails is
//! listed, not fatal (ADR-0026, ADR-0028).
//!
//! The Tool draws its settings and makes the file of one image under them; the
//! shell owns the queue, the upload area, the preview and its debounce, the run
//! that goes file by file, the progress, the results and their names, the
//! downloads and the status slot.
//!
//! What a hostile pick must not do:
//! - **Hold every image.** The queue holds handles to the files, and one file
//!   is read and decoded at a time: to read its size and make its thumbnail, to
//!   preview it, to process it. Only the preview's image stays, until another
//!   file is previewed.
//! - **Fail for all.** A file that cannot be read, is too large or is refused by
//!   the Tool fails alone, with a reason, and the rest are processed.
//! - **Name a path.** The name of a result is made safe and unique as a ZIP
//!   entry before it is shown or saved ([`names`]).

mod actions;
mod compare;
mod file;
mod format;
mod load;
mod made;
pub(in crate::shells::file_processor) mod names;
mod preview;
mod process;
mod queue;
mod results;
pub(in crate::shells::file_processor) mod save;
mod state;
mod view;

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

pub use self::made::BatchOutput;
use self::state::{BatchRun, Step, use_batch_run};
use self::view::body;
use super::file::{Controls, DrawControls};
use super::props::Source;
use crate::components::tool_status::ToolStatus;
use crate::entry::{FileProcessor, ToolView};
use crate::frame::tool_frame::ToolFrame;
use crate::shells::generator::Making;

/// What a Tool calls its files, `main`'s `FileProcessorNoun`: "1 image",
/// "3 images".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noun {
    pub one: &'static str,
    pub other: &'static str,
}

/// The icon of the Process button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionIcon {
    /// `main`'s `ImageIcon`.
    Image,
}

/// Makes the file of one image under the controls, or says why it can not,
/// `main`'s `process`. The image is read and decoded for it, and only for it:
/// the shell lets go of it when the run is over, so a Tool keeps nothing.
pub type ProcessItem<C> = fn(Rc<Source>, C) -> Making<BatchOutput>;

/// The name a result is saved under, `main`'s `getOutputName`. The shell makes
/// it safe and unique among the results.
pub type OutputName<C> = fn(&Source, &C) -> String;

/// Whether the controls are complete enough to process, `main`'s `canProcess`:
/// Image Resizer with no size is not.
pub type Ready<C> = fn(&C) -> bool;

/// A store-mode ZIP of `(path, bytes)` entries, stamped with the time in
/// milliseconds since the epoch, or why it could not be made. A Tool hands the
/// shell `logic-zip`'s `zip_store`, which the `ui` crate may not depend on.
pub type ZipFiles = fn(&[(&str, &[u8])], i64) -> Result<Vec<u8>, String>;

/// What a File Processor Tool hands its shell, for many files in and a file out
/// for each: `main`'s `FileProcessorBatchProps`.
#[derive(Clone)]
pub struct BatchProps<C: Controls> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// The upload area's button.
    pub upload_label: &'static str,
    pub noun: Noun,
    /// The `accept` of the pickers, which a drop is held to as well.
    pub accept: &'static str,
    /// The toast when some files picked are not `accept`ed: the others are kept.
    pub reject_label: &'static str,
    /// The toast when every file failed to process: the queue stays.
    pub failure_label: &'static str,
    /// The Process button: "Convert", then "Convert 3 images".
    pub action_label: &'static str,
    pub action_icon: ActionIcon,
    /// What the output pane calls a result ("Converted").
    pub result_label: &'static str,
    /// The stem of the ZIP's name: `csr-dev-tools_<prefix>_<time>.zip`.
    pub zip_prefix: &'static str,
    pub initial: C,
    /// Draws the settings above the queue.
    pub controls: DrawControls<C>,
    pub ready: Ready<C>,
    pub process: ProcessItem<C>,
    pub output_name: OutputName<C>,
    pub zip: ZipFiles,
}

/// Two Tools never share a `process`, so its address tells them apart.
impl<C: Controls> PartialEq for BatchProps<C> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.process, other.process)
            && std::ptr::fn_addr_eq(self.controls, other.controls)
            && std::ptr::fn_addr_eq(self.ready, other.ready)
            && std::ptr::fn_addr_eq(self.output_name, other.output_name)
            && std::ptr::fn_addr_eq(self.zip, other.zip)
            && (&self.title, &self.description, &self.initial)
                == (&other.title, &other.description, &other.initial)
            && self.trigger_label == other.trigger_label
            && self.upload_label == other.upload_label
            && self.noun == other.noun
            && self.accept == other.accept
            && self.reject_label == other.reject_label
            && self.failure_label == other.failure_label
            && self.action_label == other.action_label
            && self.action_icon == other.action_icon
            && self.result_label == other.result_label
            && self.zip_prefix == other.zip_prefix
    }
}

impl ToolView<FileProcessor> {
    /// A File Processor Tool's view for many files in and a file out for each:
    /// Image Converter, Image Resizer. The Tool saves nothing. Opening shows the
    /// upload area; the files picked make a queue with a live preview of one;
    /// Process makes the files one at a time; closing drops them and restores
    /// the controls.
    pub fn file_processor_batch<C: Controls>(tool: BatchProps<C>) -> Self {
        Self::new(rsx! {
            BatchShell::<C> { tool }
        })
    }
}

#[derive(Props, Clone, PartialEq)]
struct ShellProps<C: Controls> {
    tool: BatchProps<C>,
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn BatchShell<C: Controls>(props: ShellProps<C>) -> Element {
    let tool = props.tool;
    let run = use_batch_run(&tool);
    let add = use_callback(move |files: Vec<FileRef>| run.add(&files));
    rsx! {
        ToolFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            triggers: vec![tool.trigger_label],
            on_reset: move |()| run.reset(),
            {work(&tool, run, add)}
        }
    }
}

/// What the dialog holds: the settings above the queue, the status slot, and
/// the body of the step it is on.
fn work<C: Controls>(
    tool: &BatchProps<C>,
    run: BatchRun<C>,
    add: Callback<Vec<FileRef>>,
) -> Element {
    let queued = run.step() == Step::Queue && !run.items().is_empty();
    rsx! {
        div { class: "flex w-full grow flex-col gap-4 tablet:min-h-0",
            if queued {
                div { class: "flex w-full shrink-0 flex-col gap-2",
                    {run.draw_controls(tool.controls)}
                }
            }
            ToolStatus { error: run.error(), notices: run.notices(tool.noun) }
            {body(tool, run, add)}
        }
    }
}

#[cfg(test)]
mod tests;
