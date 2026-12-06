//! `FileProcessorShell`, `main`'s `src/components/common/file-processor/` (the
//! spec, `docs/ux/file-processor.md`): upload a file, process it, take the
//! result. Built so far: the single mode, with its derived `text` output, its
//! derived `assets` output ([`assets`]) and its `file` output ([`file`]), and
//! the batch mode (`multiple`, [`batch`]). Each
//! other output kind lands in its own `ui(file-processor)` PR (ADR-0038 §3).
//!
//! The Tool draws the image it is given and makes its blocks of text, or its
//! file; the shell owns the rest: the tile's button, the upload area that is the
//! one way in, the picker, what a rejected file does, the status slot and what
//! closing the dialog does. It saves nothing: files are never saved.

mod accept;
mod assets;
mod batch;
mod file;
mod intake;
mod props;
mod run;
mod upload;
mod work;

use dioxus::prelude::*;
use platform::file::FileRef;

pub use self::assets::{
    Asset, AssetGroup, AssetText, AssetsOutput, AssetsProps, ProcessAssets, Progress,
};
pub use self::batch::{
    ActionIcon, BatchOutput, BatchProps, Noun, OutputName, ProcessItem, Ready, ZipFiles,
};
pub use self::file::{
    Controls, DownloadName, DrawControls, DrawResult, FileControls, FileOutput, FileProps,
    ProcessFile, ResultView, use_file_controls,
};
pub use self::props::{DrawSource, FileProcessorProps, Process, Source, TextBlock};
use self::run::use_processor;
pub use self::upload::{Picker, UploadArea};
use self::work::{Work, work_area};
use crate::components::tool_status::ToolStatus;
use crate::entry::{FileProcessor, ToolView};
use crate::frame::tool_frame::ToolFrame;

impl ToolView<FileProcessor> {
    /// A File Processor Tool's view for one file in and a `text` output out:
    /// Image to Base64. The Tool saves nothing. Opening shows the upload area;
    /// adding a file runs the Tool at once; closing drops the file.
    pub fn file_processor_text(tool: FileProcessorProps) -> Self {
        Self::new(rsx! {
            FileProcessorShell { tool }
        })
    }
}

#[derive(Props, Clone, PartialEq)]
struct ShellProps {
    tool: FileProcessorProps,
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn FileProcessorShell(props: ShellProps) -> Element {
    let tool = props.tool;
    let mut processor = use_processor(&tool);
    let add = use_callback(move |files: Vec<FileRef>| processor.add(&files));
    let source = processor.source();
    let (blocks, error) = processor.shown();
    rsx! {
        ToolFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            triggers: vec![tool.trigger_label],
            on_reset: move |()| processor.reset(),
            div { class: "flex w-full grow flex-col gap-4 tablet:min-h-0",
                ToolStatus { error }
                if let Some(source) = source {
                    {
                        work_area(Work {
                            source: &source,
                            draw: tool.source,
                            noun: tool.noun,
                            accept: tool.accept,
                            placeholder: tool.placeholder,
                            blocks,
                            on_files: add,
                        })
                    }
                } else {
                    UploadArea {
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
