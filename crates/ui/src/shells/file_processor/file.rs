//! The `file` output of the single mode, `main`'s `SingleFileProcessor`: one
//! file in, one file out, recomputed live as the controls change. The Tool
//! draws the controls, the image and the result and makes the file; the shell
//! owns the controls and their reset, the debounce, the stale-safe run, the
//! result's object URL, the status slot and Download.

pub(super) mod context;
mod run;
mod view;

use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use platform::file::FileRef;

pub use self::context::{FileControls, use_file_controls};
use self::run::use_file_run;
use self::view::{controls_row, file_area};
use super::props::{DrawSource, Source};
use crate::components::tool_status::ToolStatus;
use crate::entry::{FileProcessor, ToolView};
use crate::frame::tool_frame::ToolFrame;
use crate::shells::generator::{Edit, Making};

/// What a Tool's controls are held as, `main`'s controls bag. A new file starts
/// from the initial value, and so does closing the dialog.
pub trait Controls: Clone + PartialEq + 'static {}

impl<T: Clone + PartialEq + 'static> Controls for T {}

/// The file a Tool made, `main`'s `Blob`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOutput {
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

/// What the result pane draws, `main`'s `renderResult` context.
pub struct ResultView<'a> {
    pub source: &'a Source,
    /// A run is waiting or running: what is shown is of an earlier input.
    pub pending: bool,
    /// The file, or none while there is a reason in the status slot.
    pub result: Option<&'a FileOutput>,
    /// A URL the page can show the file from, `main`'s `resultUrl`.
    pub url: Option<&'a str>,
}

/// Draws the controls, `main`'s `renderControls`: given the controls now and a
/// setter that takes an [`Edit`] of them. Each edit is applied to the controls
/// in use when the shell gets it, so two made before a redraw both hold, and
/// it runs the Tool again.
pub type DrawControls<C> = fn(&C, Callback<Edit<C>>) -> Element;

/// Makes the file of an image under controls, or says why it can not, `main`'s
/// `process`. It is handed the image, which the shell has decoded if it could.
pub type ProcessFile<C> = fn(Rc<Source>, C) -> Making<FileOutput>;

/// Draws the result pane, `main`'s `renderResult`.
pub type DrawResult = fn(&ResultView<'_>) -> Element;

/// The name Download gives the file, `main`'s `getDownloadFilename`.
pub type DownloadName<C> = fn(&FileOutput, &Source, &C) -> String;

/// What a File Processor Tool hands its shell, for one file in and a `file`
/// output out.
#[derive(Clone)]
pub struct FileProps<C: Controls> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    /// The upload area's button.
    pub upload_label: &'static str,
    /// What the file is called ("image").
    pub noun: &'static str,
    /// The `accept` of the picker, which a drop is held to as well.
    pub accept: &'static str,
    /// The toast for a file that is not `accept`ed.
    pub reject_label: &'static str,
    /// What the status slot says when a run fails, instead of the Tool's
    /// reason: `main`'s `errorLabel`.
    pub error_label: Option<&'static str>,
    pub initial: C,
    /// How long the controls rest before the Tool runs: `main`'s
    /// `controlsDebounceMs`. `None` runs at once.
    pub debounce: Option<Duration>,
    pub controls: DrawControls<C>,
    pub source: DrawSource,
    pub process: ProcessFile<C>,
    pub result: DrawResult,
    pub download_name: DownloadName<C>,
}

/// Two Tools never share a `process`, so its address tells them apart.
impl<C: Controls> PartialEq for FileProps<C> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.process, other.process)
            && std::ptr::fn_addr_eq(self.controls, other.controls)
            && std::ptr::fn_addr_eq(self.source, other.source)
            && std::ptr::fn_addr_eq(self.result, other.result)
            && std::ptr::fn_addr_eq(self.download_name, other.download_name)
            && (&self.title, &self.description, &self.initial)
                == (&other.title, &other.description, &other.initial)
            && (self.trigger_label, self.upload_label, self.noun)
                == (other.trigger_label, other.upload_label, other.noun)
            && (
                self.accept,
                self.reject_label,
                self.error_label,
                self.debounce,
            ) == (
                other.accept,
                other.reject_label,
                other.error_label,
                other.debounce,
            )
    }
}

impl ToolView<FileProcessor> {
    /// A File Processor Tool's view for one file in and a `file` output out:
    /// Image Compressor. The Tool saves nothing. Opening shows the upload area;
    /// adding a file runs the Tool at once, and each change to its controls
    /// runs it again; closing drops the file and the controls.
    pub fn file_processor_file<C: Controls>(tool: FileProps<C>) -> Self {
        Self::new(rsx! {
            FileShell::<C> { tool, limit: None }
        })
    }

    /// [`file_processor_file`](Self::file_processor_file) for a Tool that takes no
    /// file of more than `max_bytes`: one over it is a toast, as it is for the
    /// Tools of the other modes that limit a file, and is never read. The file
    /// is in memory whole while it is read and decoded, and again in the request
    /// to a worker, where `main` bounds nothing (#927).
    pub fn file_processor_file_limited<C: Controls>(tool: FileProps<C>, max_bytes: u64) -> Self {
        Self::new(rsx! {
            FileShell::<C> { tool, limit: Some(max_bytes) }
        })
    }
}

#[derive(Props, Clone, PartialEq)]
struct ShellProps<C: Controls> {
    tool: FileProps<C>,
    /// The most bytes of a file taken.
    limit: Option<u64>,
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn FileShell<C: Controls>(props: ShellProps<C>) -> Element {
    let tool = props.tool;
    let mut run = use_file_run(&tool, props.limit);
    let add = use_callback(move |files: Vec<FileRef>| run.add(&files));
    let source = run.source();
    let shown = run.shown();
    let error = shown.error(tool.error_label);
    rsx! {
        ToolFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            triggers: vec![tool.trigger_label],
            on_reset: move |()| run.reset(),
            div { class: "flex w-full grow flex-col gap-4 tablet:min-h-0",
                if let Some(source) = source {
                    {controls_row(&tool, &run)}
                    ToolStatus { error }
                    {file_area(&tool, &run, &source, &shown, add)}
                } else {
                    ToolStatus { error }
                    super::UploadArea {
                        label: tool.upload_label,
                        noun: tool.noun,
                        accept: tool.accept,
                        on_files: add,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
