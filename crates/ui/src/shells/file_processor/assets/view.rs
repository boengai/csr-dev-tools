//! What the `assets` output draws around its files: the controls row, the two
//! panes, the Process button under the input and Download ZIP under the output
//! (`docs/ux/file-processor.md`).

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::cards::output;
use super::run::{AssetsRun, Shown};
use super::save::save_zip;
use super::{AssetsProps, Controls};
use crate::components::button::{Button, ButtonVariant};
use crate::components::icons::DownloadIcon;
use crate::components::tool_status::ToolStatus;
use crate::shells::file_processor::props::Source;
use crate::shells::file_processor::upload::UploadArea;
use crate::shells::file_processor::work::{Panes, panes, picker};
use crate::shells::generator::Edit;
use crate::shells::generator::action::ModEnterAction;

/// The Tool's controls, above the status slot, drawn from the controls now. A
/// Tool with none draws no row.
pub(super) fn controls_row<C: Controls>(tool: &AssetsProps<C>, run: &AssetsRun<C>) -> Element {
    let run = *run;
    let edit = Callback::new(move |edit: Edit<C>| run.edit(edit));
    match tool.controls {
        Some(draw) => draw(&run.controls(), edit),
        None => rsx! {},
    }
}

/// What the run says while it is awaited: the Tool's label, and how far it has
/// got once the Tool has said.
fn pending_text(label: &str, progress: Option<(usize, usize)>) -> String {
    progress.map_or_else(
        || label.to_owned(),
        |(current, total)| format!("{label} {current}/{total}"),
    )
}

/// The image and its controls' preview on the left, with the Process button and
/// "Choose another" under it; the files on the right, with Download ZIP under
/// them once there are files that no run is waiting to replace.
pub(super) fn assets_area<C: Controls>(
    tool: &AssetsProps<C>,
    source: &Rc<Source>,
    shown: &Shown,
    on_files: Callback<Vec<FileRef>>,
    on_press: Callback<()>,
) -> Element {
    let pending = pending_text(tool.pending_label, shown.progress);
    let action = tool.action_label.map(|label| {
        rsx! {
            ModEnterAction {
                label: if shown.pending { pending.clone() } else { label.to_owned() },
                disabled: shown.pending,
                on_trigger: on_press,
            }
        }
    });
    let made = shown.made.as_deref();
    let zip = made.filter(|_| !shown.pending).map(|_| {
        let (made, zip, prefix) = (shown.made.clone(), tool.zip, tool.zip_prefix);
        rsx! {
            Button {
                block: true,
                icon: rsx! {
                    DownloadIcon {}
                },
                variant: ButtonVariant::Primary,
                on_click: move |()| {
                    if let Some(made) = &made {
                        save_zip(made, zip, prefix);
                    }
                },
                "Download ZIP"
            }
        }
    });
    let empty = if shown.pending {
        &pending
    } else {
        tool.placeholder
    };
    panes(Panes {
        input: (tool.source)(source),
        picker: rsx! {
            div { class: "flex flex-col gap-2",
                {action}
                {picker(tool.noun, tool.accept, on_files)}
            }
        },
        output: output(made, empty, shown.pending),
        output_footer: zip,
        rail: false,
    })
}

/// What the dialog holds: the upload area until a file is added, then the
/// controls, the status slot and the two panes.
pub(super) fn work<C: Controls>(
    tool: &AssetsProps<C>,
    run: &AssetsRun<C>,
    on_files: Callback<Vec<FileRef>>,
    on_press: Callback<()>,
) -> Element {
    let shown = run.shown();
    let error = shown.error(tool.error_label);
    rsx! {
        div { class: "flex w-full grow flex-col gap-4 tablet:min-h-0",
            if let Some(source) = run.source() {
                {controls_row(tool, run)}
                ToolStatus { error }
                {assets_area(tool, &source, &shown, on_files, on_press)}
            } else {
                ToolStatus { error }
                UploadArea {
                    label: tool.upload_label,
                    noun: tool.noun,
                    accept: tool.accept,
                    on_files,
                }
            }
        }
    }
}
