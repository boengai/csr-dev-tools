//! The binding to the pdf-lib bridge's export.

use js_sys::{Array, Promise, Uint8Array, Uint32Array};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::{Merged, Source};
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    /// A promise of a [`Done`], which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn merge(this: &Module, sources: &Array) -> Promise;

    /// One entry of the bridge's `sources`, a plain object.
    type Entry;

    #[wasm_bindgen(constructor, js_class = "Object")]
    fn new() -> Entry;

    #[wasm_bindgen(method, setter = bytes)]
    fn set_bytes(this: &Entry, bytes: &Uint8Array);

    #[wasm_bindgen(method, setter = pages)]
    fn set_pages(this: &Entry, pages: &Uint32Array);

    /// The bridge's `Merged`.
    type Done;

    #[wasm_bindgen(method, getter, js_name = pageCount)]
    fn page_count(this: &Done) -> u32;

    #[wasm_bindgen(method, getter)]
    fn pdf(this: &Done) -> Uint8Array;

    /// An `Array<number>`.
    #[wasm_bindgen(method, getter)]
    fn skipped(this: &Done) -> JsValue;
}

pub(super) async fn merge(url: &str, sources: &[Source<'_>]) -> Result<Merged, BridgeError> {
    let module: Module = load(url).await?.unchecked_into();
    // Each file is copied into the JavaScript heap, so a memory growth in
    // `wasm` while the merge waits cannot detach what the bridge reads. An
    // entry that names no page needs no copy, and entries over the same slice
    // share one, which is how the bridge knows they are one file.
    let mut copies: Vec<(&[u8], Uint8Array)> = Vec::new();
    let list = Array::new();
    for source in sources {
        let entry = Entry::new();
        let bytes = if source.pages.is_empty() {
            Uint8Array::new_with_length(0)
        } else if let Some((_, copy)) = copies
            .iter()
            .find(|(known, _)| std::ptr::eq(*known, source.bytes))
        {
            copy.clone()
        } else {
            let copy = Uint8Array::from(source.bytes);
            copies.push((source.bytes, copy.clone()));
            copy
        };
        entry.set_bytes(&bytes);
        entry.set_pages(&Uint32Array::from(source.pages));
        list.push(&entry);
    }
    let done: Done = module
        .merge(&list)
        .await
        .map_err(|thrown: JsValue| BridgeError::Engine(message(&thrown)))?
        .unchecked_into();
    Ok(Merged {
        page_count: done.page_count(),
        pdf: done.pdf().to_vec(),
        skipped: Uint32Array::new(&done.skipped()).to_vec(),
    })
}
