//! The binding to the pdf.js bridge's exports.

use js_sys::{Promise, Uint8Array};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::Page;
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    /// A promise of a [`Handle`], which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn open(this: &Module, worker_url: &str, bytes: &Uint8Array) -> Promise;

    /// Closes a document, or the one a promise will give, and reports nothing.
    #[wasm_bindgen(method)]
    fn discard(this: &Module, doc: &JsValue);

    /// The bridge's `Doc`.
    type Handle;

    #[wasm_bindgen(method, getter, js_name = pageCount)]
    fn page_count(this: &Handle) -> u32;

    /// A promise of a [`Drawn`], which rejects with an `Error`.
    #[wasm_bindgen(method, js_name = renderPage)]
    fn render_page(this: &Handle, index: u32, scale: f64) -> Promise;

    /// A promise of nothing, which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn close(this: &Handle) -> Promise;

    /// The bridge's `Page`.
    type Drawn;

    #[wasm_bindgen(method, getter)]
    fn width(this: &Drawn) -> u32;

    #[wasm_bindgen(method, getter)]
    fn height(this: &Drawn) -> u32;

    #[wasm_bindgen(method, getter)]
    fn png(this: &Drawn) -> Uint8Array;
}

fn engine(thrown: &JsValue) -> BridgeError {
    BridgeError::Engine(message(thrown))
}

/// An `open` in flight. Dropped before it ends, it closes the document the load
/// goes on to open: the load is a promise, and no drop can stop it.
struct Opening {
    module: Module,
    promise: Promise,
    ended: bool,
}

impl Drop for Opening {
    fn drop(&mut self) {
        if !self.ended {
            self.module.discard(&self.promise);
        }
    }
}

/// An opened document. Dropping it closes it.
pub(super) struct Opened {
    module: Module,
    handle: Handle,
}

impl Opened {
    pub(super) async fn new(
        url: &str,
        worker_url: &str,
        bytes: &[u8],
    ) -> Result<Self, BridgeError> {
        let loaded = load(url).await?;
        let module: Module = loaded.clone().unchecked_into();
        // The copy lives in the JavaScript heap, so a memory growth in `wasm`
        // while the load waits cannot detach what pdf.js reads, and pdf.js hands
        // the buffer to its worker, which would empty a view of `wasm`'s memory.
        let copy = Uint8Array::from(bytes);
        let mut opening = Opening {
            promise: module.open(worker_url, &copy),
            module: loaded.unchecked_into(),
            ended: false,
        };
        let done = opening.promise.clone().await;
        opening.ended = true;
        let handle = done.map_err(|thrown| engine(&thrown))?.unchecked_into();
        Ok(Self { module, handle })
    }

    pub(super) fn page_count(&self) -> u32 {
        self.handle.page_count()
    }

    pub(super) async fn render_page(&self, index: u32, scale: f64) -> Result<Page, BridgeError> {
        let drawn: Drawn = self
            .handle
            .render_page(index, scale)
            .await
            .map_err(|thrown| engine(&thrown))?
            .unchecked_into();
        Ok(Page {
            height: drawn.height(),
            png: drawn.png().to_vec(),
            width: drawn.width(),
        })
    }

    pub(super) async fn close(&self) -> Result<(), BridgeError> {
        self.handle
            .close()
            .await
            .map(drop)
            .map_err(|thrown| engine(&thrown))
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        // A drop has nowhere to report to, and a closed document closes again to no effect.
        self.module.discard(&self.handle);
    }
}
