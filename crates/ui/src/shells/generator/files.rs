//! The `files` output, `main`'s `kind: 'files'` in `GeneratorOutput.tsx`: named
//! text blocks, each with a Copy in its label, and a Download for each file, and
//! one for all of them, at the bottom. A key pair is the Tool that has it.

use std::fmt;

use dioxus::prelude::*;

use super::downloads::{Downloads, Saver};
use super::props::{Draw, GeneratorProps, Making, Options};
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

/// The output region (`data-slot="tool-output"`): a block for each file, then
/// the Downloads, or the placeholder in a box while there are no files.
pub(super) fn files_output(output: FilesOutput, files: &[GeneratorFile], saver: &Saver) -> Element {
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
                    Downloads { files: files.to_vec(), saver: saver.clone() }
                }
            }
        }
    }
}
