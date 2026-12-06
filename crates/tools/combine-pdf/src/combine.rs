//! The PDF the pages make, `main`'s `combinePdfPages` (`src/utils/combine-pdf.ts`).
//!
//! The pages go to pdf-lib in the order they are in, one entry for each run of
//! pages of one file. pdf-lib does not decrypt, and copies blank pages out of an
//! encrypted file it is told to read anyway, so it reads each file as it is
//! first, and only a file it could not read goes through `logic-pdf-decrypt`
//! and is merged again. A file neither can read is left out of the PDF and
//! named, once.
//!
//! What the browser does (reading a file, the bridge) is [`Host`], so that the
//! rest runs natively.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use bridges::BridgeError;
use bridges::pdf_lib::{Merged, Source};
use ui::kits::sortable_pdf::{Compiled, PdfBytes};

/// What a failure with no message says, as `main`'s `errorFallback`.
const FAILED: &str = "Failed to generate PDF";

/// One card: a page of one of the added files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Page {
    /// Names the added file. Two files of one name have two.
    pub(crate) file: u64,
    pub(crate) name: String,
    /// The page's place in its file, from 0.
    pub(crate) index: u32,
}

/// What the merge asks of the browser.
pub(crate) trait Host {
    /// The bytes of an added file, or `None` when the browser cannot read them.
    async fn read(&self, file: u64) -> Option<Vec<u8>>;

    /// pdf-lib's merge of `sources`.
    async fn merge(&self, sources: &[Source<'_>]) -> Result<Merged, BridgeError>;
}

/// What the merge has learnt of the files: `Some` holds a file's decrypted bytes
/// and `None` says that it cannot be decrypted. A file is decrypted once,
/// however often its pages are put in another order.
pub(crate) type Kept = Rc<RefCell<HashMap<u64, Option<Rc<Vec<u8>>>>>>;

/// A file's bytes, as they came or as decrypted.
enum Bytes {
    Raw(Vec<u8>),
    Decrypted(Rc<Vec<u8>>),
}

impl Bytes {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Raw(bytes) => bytes,
            Self::Decrypted(bytes) => bytes,
        }
    }
}

/// Merges `pages` in order. An `Err` is the bridge's message.
pub(crate) async fn combine<H: Host>(
    host: &H,
    kept: &Kept,
    pages: &[Page],
) -> Result<Compiled, String> {
    let files = files_of(pages);
    keep_only(kept, files.iter().map(|&(id, _)| id));
    let mut usable: Vec<(u64, Bytes)> = Vec::new();
    let mut failed: Vec<u64> = Vec::new();
    for &(id, _) in &files {
        let known = kept.borrow().get(&id).cloned();
        match known {
            Some(Some(bytes)) => usable.push((id, Bytes::Decrypted(bytes))),
            Some(None) => failed.push(id),
            None => match host.read(id).await {
                Some(raw) => usable.push((id, Bytes::Raw(raw))),
                None => failed.push(id),
            },
        }
    }
    let (mut merged, unreadable) = attempt(host, pages, &usable).await?;
    let mut recovered = false;
    for id in unreadable {
        let Some(place) = usable.iter().position(|(file, _)| *file == id) else {
            continue;
        };
        match usable.remove(place).1 {
            Bytes::Raw(raw) => match decrypt_once(kept, id, &raw) {
                Some(decrypted) => {
                    usable.push((id, Bytes::Decrypted(decrypted)));
                    recovered = true;
                }
                None => failed.push(id),
            },
            Bytes::Decrypted(_) => failed.push(id),
        }
    }
    // With nothing recovered, the first merge already holds every page there is.
    if recovered {
        let (again, unreadable) = attempt(host, pages, &usable).await?;
        merged = again;
        failed.extend(unreadable);
    }
    let skipped = files
        .into_iter()
        .filter(|(id, _)| failed.contains(id))
        .map(|(_, name)| name)
        .collect();
    Ok(Compiled {
        bytes: PdfBytes::new(merged.pdf),
        skipped,
    })
}

/// Drops what is kept of every file that is not among `files`: a file with no
/// card left holds no memory, as `main`'s `WeakMap` lets a `File` go.
pub(crate) fn keep_only(kept: &Kept, files: impl IntoIterator<Item = u64>) {
    let files: Vec<u64> = files.into_iter().collect();
    kept.borrow_mut().retain(|id, _| files.contains(id));
}

/// The added files the pages are of, in the order they first appear.
fn files_of(pages: &[Page]) -> Vec<(u64, String)> {
    let mut files: Vec<(u64, String)> = Vec::new();
    for page in pages {
        if !files.iter().any(|(id, _)| *id == page.file) {
            files.push((page.file, page.name.clone()));
        }
    }
    files
}

/// The pages of the `usable` files as runs of one file's pages, in order. A file
/// whose pages are apart is more than one run, each its own entry.
fn runs_of(pages: &[Page], usable: &[(u64, Bytes)]) -> Vec<(u64, Vec<u32>)> {
    let mut runs: Vec<(u64, Vec<u32>)> = Vec::new();
    for page in pages {
        if !usable.iter().any(|(id, _)| *id == page.file) {
            continue;
        }
        match runs.last_mut() {
            Some((file, run)) if *file == page.file => run.push(page.index),
            _ => runs.push((page.file, vec![page.index])),
        }
    }
    runs
}

/// One merge of the `usable` files, and the files pdf-lib could not read.
async fn attempt<H: Host>(
    host: &H,
    pages: &[Page],
    usable: &[(u64, Bytes)],
) -> Result<(Merged, Vec<u64>), String> {
    let runs = runs_of(pages, usable);
    let sources: Vec<Source> = runs
        .iter()
        .filter_map(|(file, run)| {
            let (_, bytes) = usable.iter().find(|(id, _)| id == file)?;
            Some(Source {
                bytes: bytes.as_slice(),
                pages: run,
            })
        })
        .collect();
    let merged = host.merge(&sources).await.map_err(|error| {
        let message = error.to_string();
        if message.is_empty() {
            FAILED.to_owned()
        } else {
            message
        }
    })?;
    let mut unreadable: Vec<u64> = Vec::new();
    for entry in &merged.skipped {
        if let Some((file, _)) = usize::try_from(*entry)
            .ok()
            .and_then(|entry| runs.get(entry))
            && !unreadable.contains(file)
        {
            unreadable.push(*file);
        }
    }
    Ok((merged, unreadable))
}

/// A file's decrypted bytes, or `None` if it cannot be decrypted, either way
/// kept.
fn decrypt_once(kept: &Kept, file: u64, raw: &[u8]) -> Option<Rc<Vec<u8>>> {
    let decrypted = logic_pdf_decrypt::decrypt(raw).ok().map(Rc::new);
    kept.borrow_mut().insert(file, decrypted.clone());
    decrypted
}
