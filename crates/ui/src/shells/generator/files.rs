//! The `files` output, `main`'s `kind: 'files'` in `GeneratorOutput.tsx`: named
//! text blocks, each with a Copy in its label, and a Download for each file, and
//! one for all of them, at the bottom. A key pair is the Tool that has it.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::timers::Timeout;

use super::props::{Draw, GeneratorProps, Making, Options};
use crate::components::button::{Button, ButtonSize};
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;
use crate::shells::text_output::code_block;

/// One file of a `files` output, `main`'s `GeneratorFile`: a block with a Copy,
/// and a file a Download saves.
#[derive(Clone, PartialEq, Eq)]
pub struct GeneratorFile {
    /// What the file is saved as, and what its Download is named for.
    pub filename: String,
    /// Names the block ("Public key (SPKI)"), and its Copy.
    pub label: String,
    /// The type the browser is told the file has.
    pub mime_type: &'static str,
    /// What the block shows, copies and saves.
    pub value: String,
}

/// Names the file and nothing of what is in it: a file can be a private key,
/// and logging one never shows it.
impl fmt::Debug for GeneratorFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GeneratorFile({})", self.filename)
    }
}

/// A `files` output, `main`'s `kind: 'files'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilesOutput {
    /// The empty state, phrased as an instruction.
    pub placeholder: &'static str,
}

/// What a Generator Tool hands its shell, for a `random` run that waits and a
/// `files` output: RSA Key Generator.
pub type FilesProps<O> = GeneratorProps<O, GenerateFiles<O>, FilesOutput>;

/// The files for options, some time later: [`Generate`](super::Generate) for a
/// Tool whose work waits for the browser, as RSA's keys do. It takes the
/// options, owned, since what it returns outlives the call. The output of a run
/// that a newer run, or the dialog closing, came before is dropped.
pub type GenerateFiles<O> = fn(O) -> Making<Vec<GeneratorFile>>;

impl<O: Options> Draw for GenerateFiles<O> {
    fn is(self, other: Self) -> bool {
        std::ptr::fn_addr_eq(self, other)
    }
}

/// Browsers drop back-to-back programmatic downloads, so Download all spaces
/// them, as `main`'s `DOWNLOAD_ALL_STAGGER_MS`.
const STAGGER: Duration = Duration::from_millis(100);

/// The output region (`data-slot="tool-output"`): a block for each file, then
/// the Downloads, or the placeholder in a box while there are no files.
pub(super) fn files_output(output: FilesOutput, files: &[GeneratorFile]) -> Element {
    let placeholder = output.placeholder;
    rsx! {
        div {
            class: "flex min-h-0 w-full grow flex-col",
            "data-has-value": (!files.is_empty()).then_some(""),
            "data-output-kind": "files",
            "data-slot": "tool-output",
            if files.is_empty() {
                section { class: "flex min-h-0 w-full grow flex-col gap-1",
                    pre { class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                        span { class: "text-gray-600", "{placeholder}" }
                    }
                }
            } else {
                div { class: "flex min-h-0 w-full grow flex-col gap-4",
                    for file in files {
                        Fragment { key: "{file.filename}",
                            {code_block(&file.label, &file.label, placeholder, &file.value)}
                        }
                    }
                    Downloads { files: files.to_vec() }
                }
            }
        }
    }
}

/// Saves `file`, and says how it went in a toast.
fn save(file: &GeneratorFile) {
    match platform::download::save_bytes(file.value.as_bytes(), file.mime_type, &file.filename) {
        Ok(()) => toast::success(format!("Downloaded {}", file.filename)),
        Err(error) => {
            warn!("{} could not be saved: {error}", file.filename);
            toast::error(format!("Failed to create {}", file.filename));
        }
    }
}

/// A Download for each file, and Download all when there are several.
#[component]
fn Downloads(files: Vec<GeneratorFile>) -> Element {
    // Held so that Download all can ask again, and dropped with the output,
    // which cancels the files that are still waiting.
    let waiting = use_hook(|| Rc::new(RefCell::new(Vec::<Timeout>::new())));
    let all = {
        let files = files.clone();
        move |()| {
            let mut timers = waiting.borrow_mut();
            timers.clear();
            for (place, file) in (0_u32..).zip(&files) {
                let file = file.clone();
                timers.extend(Timeout::start(STAGGER * place, move || save(&file)).ok());
            }
        }
    };
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for file in files.iter() {
                DownloadButton {
                    key: "{file.filename}",
                    label: format!("Download {}", file.filename),
                    on_click: {
                        let file = file.clone();
                        move |()| save(&file)
                    },
                }
            }
            if files.len() > 1 {
                DownloadButton { label: "Download all", on_click: all }
            }
        }
    }
}

#[component]
fn DownloadButton(label: String, on_click: EventHandler<()>) -> Element {
    rsx! {
        Button {
            size: ButtonSize::Small,
            icon: rsx! {
                DownloadIcon { size: 14 }
            },
            on_click,
            "{label}"
        }
    }
}
