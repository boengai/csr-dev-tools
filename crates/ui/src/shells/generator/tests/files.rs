//! The `files` output: a block for each file with its Copy and Download, and
//! what a file shows when it is logged.

use dioxus::core::Mutation;

use super::super::downloads::use_saver;
use super::super::files::{FilesOutput, GeneratorFile, files_output};
use super::*;

pub(super) fn file(name: &str, value: &str) -> GeneratorFile {
    GeneratorFile {
        filename: name.to_owned(),
        label: format!("Key {name}"),
        mime_type: "application/x-pem-file",
        value: value.to_owned(),
    }
}

/// A file's `Debug` names it and shows none of what it holds: it can be a
/// private key.
#[test]
fn a_file_shows_nothing_of_its_text_when_logged() {
    let shown = format!("{:?}", file("private.pem", "-----BEGIN PRIVATE KEY-----"));
    assert_eq!(shown, "GeneratorFile(private.pem)");
}

pub(super) const OUTPUT: FilesOutput = FilesOutput {
    placeholder: "Press Generate to create a key pair",
};

fn drawn(files: Vec<GeneratorFile>) -> Vec<Mutation> {
    VirtualDom::new_with_props(
        |files: Vec<GeneratorFile>| {
            let saver = use_saver();
            files_output(OUTPUT, &files, &saver)
        },
        files,
    )
    .rebuild_to_vec()
    .edits
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// Each file is a block under its label with a Copy, and its own Download; with
/// more than one there is Download all too.
#[test]
fn each_file_is_a_block_with_a_download_and_there_is_download_all() {
    let shown = texts(&drawn(vec![
        file("public.pem", "PUB"),
        file("private.pem", "PRIV"),
    ]));
    for want in [
        "Key public.pem",
        "PUB",
        "Key private.pem",
        "PRIV",
        "Download public.pem",
        "Download private.pem",
        "Download all",
    ] {
        assert!(shown.contains(&want.to_owned()), "{want}: {shown:?}");
    }
    assert!(!shown.contains(&OUTPUT.placeholder.to_owned()));
}

#[test]
fn a_lone_file_has_no_download_all() {
    let shown = texts(&drawn(vec![file("public.pem", "PUB")]));
    assert!(shown.contains(&"Download public.pem".to_owned()));
    assert!(!shown.contains(&"Download all".to_owned()), "{shown:?}");
}

#[test]
fn with_no_files_there_is_the_placeholder_and_no_download() {
    let edits = drawn(Vec::new());
    assert_eq!(texts(&edits), [OUTPUT.placeholder]);
}
