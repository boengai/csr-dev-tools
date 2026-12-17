//! What the file mode draws: the controls row, the two panes, and Download
//! under the result (`docs/ux/file-processor.md`).

use std::rc::Rc;

use dioxus::prelude::*;
use platform::file::FileRef;

use super::run::{FileRun, Made, Shown};
use super::{Controls, FileProps, ResultView};
use crate::components::button::{Button, ButtonVariant};
use crate::components::icons::DownloadIcon;
use crate::shells::file_processor::props::Source;
use crate::shells::file_processor::work::{Panes, panes, picker};
use crate::shells::generator::Edit;

/// The Tool's controls, above the status slot, drawn from the controls now.
pub(super) fn controls_row<C: Controls>(tool: &FileProps<C>, run: &FileRun<C>) -> Element {
    let run = *run;
    let edit = Callback::new(move |edit: Edit<C>| run.edit(edit));
    (tool.controls)(&run.controls(), edit)
}

/// The image and the result side by side, with Download under the result once
/// there is one that no run is waiting to replace.
pub(super) fn file_area<C: Controls>(
    tool: &FileProps<C>,
    run: &FileRun<C>,
    source: &Rc<Source>,
    shown: &Shown,
    on_files: Callback<Vec<FileRef>>,
) -> Element {
    let (run, made) = (*run, shown.made());
    let view = ResultView {
        source,
        pending: shown.pending(),
        result: made.map(Made::output),
        url: made.and_then(|made| made.url()),
    };
    let download = (made.is_some() && !shown.pending()).then(|| {
        let name = tool.download_name;
        rsx! {
            Button {
                block: true,
                icon: rsx! {
                    DownloadIcon {}
                },
                variant: ButtonVariant::Primary,
                on_click: move |()| run.download(name),
                "Download"
            }
        }
    });
    panes(Panes {
        input: (tool.source)(source),
        picker: picker(tool.noun, tool.accept, on_files),
        output: (tool.result)(&view),
        output_footer: download,
        rail: false,
    })
}
