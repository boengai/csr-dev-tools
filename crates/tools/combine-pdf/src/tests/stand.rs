//! The stand-in for the browser that the merge's cases run on.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use bridges::BridgeError;
use bridges::pdf_lib::{Merged, Source};

use ui::kits::sortable_pdf::Compiled;

use crate::combine::{Host, Page};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../logic/pdf-decrypt/tests/fixtures/pdf/",
            $name
        ))
        .to_vec()
    };
}

/// The label a stand-in file shows in the merged bytes: a decrypted file is a
/// PDF of the decrypt step's, and the others are the words they hold.
fn label(bytes: &[u8]) -> String {
    if bytes.starts_with(b"%PDF") {
        "pdf".to_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn holds_encrypt(bytes: &[u8]) -> bool {
    bytes.windows(8).any(|window| window == b"/Encrypt")
}

/// One merge entry: the label of the file and the pages taken from it.
pub(super) type Entry = (String, Vec<u32>);

/// pdf-lib as far as the merge needs it: a file that holds `/Encrypt` is
/// unreadable, and so is a file the test lists. A page is `<label><page>;` in
/// the bytes, so that the order is plain to read.
#[derive(Default)]
pub(super) struct Stand {
    pub(super) files: HashMap<u64, Option<Vec<u8>>>,
    pub(super) unreadable: Vec<&'static str>,
    pub(super) failure: Option<BridgeError>,
    /// Fails only this merge of the Tool's (the first is 0), not every one.
    pub(super) fail_on: Option<usize>,
    pub(super) reads: RefCell<Vec<u64>>,
    /// Each merge: its entries as the label of the file and its pages.
    pub(super) merges: RefCell<Vec<Vec<Entry>>>,
}

impl Host for Stand {
    fn read(&self, file: u64) -> impl Future<Output = Option<Vec<u8>>> {
        self.reads.borrow_mut().push(file);
        std::future::ready(self.files.get(&file).and_then(Clone::clone))
    }

    fn merge(&self, sources: &[Source<'_>]) -> impl Future<Output = Result<Merged, BridgeError>> {
        std::future::ready(self.merged(sources))
    }
}

impl Stand {
    fn merged(&self, sources: &[Source<'_>]) -> Result<Merged, BridgeError> {
        let this = self.merges.borrow().len();
        self.merges.borrow_mut().push(
            sources
                .iter()
                .map(|source| (label(source.bytes), source.pages.to_vec()))
                .collect(),
        );
        if let Some(failure) = &self.failure
            && self.fail_on.is_none_or(|on| on == this)
        {
            return Err(failure.clone());
        }
        let mut merged = Merged::default();
        for (place, source) in (0..).zip(sources) {
            let name = label(source.bytes);
            if holds_encrypt(source.bytes) || self.unreadable.contains(&name.as_str()) {
                merged.skipped.push(place);
                continue;
            }
            for page in source.pages {
                merged.pdf.extend(format!("{name}{page};").bytes());
                merged.page_count += 1;
            }
        }
        Ok(merged)
    }
}

impl Stand {
    pub(super) fn with(files: Vec<(u64, Option<Vec<u8>>)>) -> Self {
        Self {
            files: files.into_iter().collect(),
            ..Self::default()
        }
    }
}

pub(super) fn page(file: u64, name: &str, index: u32) -> Page {
    Page {
        file,
        name: name.to_owned(),
        index,
    }
}

pub(super) fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let Poll::Ready(made) = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("the stand-in browser answers at once")
    };
    made
}

pub(super) fn text(bytes: &Compiled) -> String {
    String::from_utf8_lossy(bytes.bytes.as_slice()).into_owned()
}
