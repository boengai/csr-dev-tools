//! The browser's side of the merge: the files it reads and pdf-lib's bridge.

use std::collections::HashMap;

use bridges::BridgeError;
use bridges::pdf_lib::{self, Merged, Source};
use platform::file::FileRef;
use ui::kits::sortable_pdf::{Compiled, PageItem};

use crate::combine::{Host, Kept, Page, combine};

struct Browser {
    files: HashMap<u64, FileRef>,
}

impl Host for Browser {
    async fn read(&self, file: u64) -> Option<Vec<u8>> {
        self.files.get(&file)?.read().await.ok()
    }

    async fn merge(&self, sources: &[Source<'_>]) -> Result<Merged, BridgeError> {
        pdf_lib::merge(&platform::bridges::PDF_LIB.to_string(), sources).await
    }
}

/// The PDF the cards make: what `use_pdf_compile` runs.
pub(crate) async fn run(items: Vec<PageItem>, kept: &Kept) -> Result<Compiled, String> {
    let pages: Vec<Page> = items
        .iter()
        .map(|item| Page {
            file: item.file_id,
            name: item.file_name.clone(),
            index: item.page_index,
        })
        .collect();
    let files = items
        .into_iter()
        .map(|item| (item.file_id, item.file))
        .collect();
    combine(&Browser { files }, kept, &pages).await
}
