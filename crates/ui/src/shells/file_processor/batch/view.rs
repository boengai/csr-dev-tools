//! What the batch draws on each step: the upload area, the queue, the run's
//! progress, the results.

use dioxus::prelude::*;
use platform::file::FileRef;

use super::queue::queue;
use super::results::results;
use super::state::{BatchRun, Step};
use super::{BatchProps, Controls};
use crate::components::noto_emoji::{Emoji, NotoEmoji};
use crate::components::progress_bar::ProgressBar;
use crate::shells::file_processor::upload::UploadArea;

/// The robot and how far the run has got: "2 of 5".
fn processing<C: Controls>(run: BatchRun<C>) -> Element {
    let (done, total) = *run.s().progress.read();
    let percent = if total == 0 {
        0.0
    } else {
        f64::from(u32::try_from(done).unwrap_or(u32::MAX))
            / f64::from(u32::try_from(total).unwrap_or(u32::MAX))
            * 100.0
    };
    rsx! {
        div {
            class: "flex w-full grow flex-col items-center justify-center gap-6",
            "aria-live": "polite",
            NotoEmoji { emoji: Emoji::Robot, size: 120 }
            div { class: "flex w-full flex-col items-center gap-2 desktop:w-8/10",
                ProgressBar { value: percent }
                span { class: "text-body-sm text-gray-400", "{done} of {total}" }
            }
        }
    }
}

/// The step the dialog is on.
pub(super) fn body<C: Controls>(
    tool: &BatchProps<C>,
    run: BatchRun<C>,
    add: Callback<Vec<FileRef>>,
) -> Element {
    match run.step() {
        Step::Processing => processing(run),
        Step::Results => results(tool, run),
        Step::Queue if run.s().items.read().is_empty() => rsx! {
            UploadArea {
                label: tool.upload_label,
                noun: tool.noun.one,
                plural: tool.noun.other,
                accept: tool.accept,
                on_files: add,
            }
        },
        Step::Queue => queue(tool, run, add),
    }
}
