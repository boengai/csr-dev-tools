//! The binding to the Monaco bridge's exports.

use js_sys::futures::spawn_local;
use js_sys::{Array, Object, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};

use super::{Entry, Marker, Options, Severity, Theme, Urls};
use crate::BridgeError;
use crate::loader::{load, message};

#[wasm_bindgen]
extern "C" {
    /// The bridge module, as `import()` gives it.
    type Module;

    /// A promise of a [`Handle`], which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn mount(
        this: &Module,
        urls: &Object,
        options: &Object,
        on_change: &Closure<dyn FnMut()>,
        on_markers: &Closure<dyn FnMut(Array)>,
        cancel: &Object,
    ) -> Promise;

    /// Takes down the playground, or the one a promise will give, and reports nothing.
    #[wasm_bindgen(method)]
    fn discard(this: &Module, playground: &JsValue);

    /// The bridge's `Playground`.
    type Handle;

    #[wasm_bindgen(method, getter)]
    fn value(this: &Handle) -> String;

    #[wasm_bindgen(method, catch, js_name = setValue)]
    fn set_value(this: &Handle, doc: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = setOutput)]
    fn set_output(this: &Handle, text: &str) -> Result<(), JsValue>;

    /// A promise of the emitted text, which rejects with an `Error`.
    #[wasm_bindgen(method)]
    fn emit(this: &Handle) -> Promise;

    #[wasm_bindgen(method, catch, js_name = setTheme)]
    fn set_theme(this: &Handle, theme: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn layout(this: &Handle) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn dispose(this: &Handle) -> Result<(), JsValue>;

    /// The bridge's `Marker`.
    type RawMarker;

    #[wasm_bindgen(method, getter)]
    fn column(this: &RawMarker) -> u32;

    #[wasm_bindgen(method, getter, js_name = endColumn)]
    fn end_column(this: &RawMarker) -> u32;

    #[wasm_bindgen(method, getter, js_name = endLine)]
    fn end_line(this: &RawMarker) -> u32;

    #[wasm_bindgen(method, getter)]
    fn line(this: &RawMarker) -> u32;

    #[wasm_bindgen(method, getter)]
    fn message(this: &RawMarker) -> String;

    #[wasm_bindgen(method, getter)]
    fn severity(this: &RawMarker) -> u32;
}

fn engine(thrown: &JsValue) -> BridgeError {
    BridgeError::Engine(message(thrown))
}

fn object(entries: &[(&str, Entry<'_>)]) -> Result<Object, BridgeError> {
    let object = Object::new();
    for (name, entry) in entries {
        let Entry::Text(text) = entry;
        Reflect::set(&object, &JsValue::from_str(name), &JsValue::from_str(text))
            .map_err(|thrown| engine(&thrown))?;
    }
    Ok(object)
}

fn markers(raw: &Array) -> Vec<Marker> {
    raw.iter()
        .map(|item| {
            let marker: RawMarker = item.unchecked_into();
            Marker {
                column: marker.column(),
                end_column: marker.end_column(),
                end_line: marker.end_line(),
                line: marker.line(),
                message: marker.message(),
                severity: Severity::from_code(marker.severity()),
            }
        })
        .collect()
}

/// The two closures the bridge calls: a change of the document, and the markers.
type Callbacks = (Closure<dyn FnMut()>, Closure<dyn FnMut(Array)>);

/// A `mount` in flight. Dropped before it ends, it takes down the playground the
/// load goes on to make: the load is a promise, and no drop can stop it. The
/// callbacks live until then, since the playground may still call one before it
/// is taken down, and a dropped closure called panics.
struct Mounting {
    /// The bridge reads its `cancelled` before it makes an editor.
    cancel: Object,
    module: Module,
    promise: Promise,
    callbacks: Option<Callbacks>,
}

impl Mounting {
    /// The callbacks, now that the load has ended and the playground owns them.
    fn finish(mut self) -> Option<Callbacks> {
        self.callbacks.take()
    }
}

impl Drop for Mounting {
    fn drop(&mut self) {
        if let Some(callbacks) = self.callbacks.take() {
            // A mount that has not made its editors makes none; one that has is discarded below.
            // A plain object cannot refuse the write, so there is no error to report.
            Reflect::set(
                &self.cancel,
                &JsValue::from_str("cancelled"),
                &JsValue::TRUE,
            )
            .ok();
            let module: Module = self.module.clone().unchecked_into();
            let promise = self.promise.clone();
            spawn_local(async move {
                if let Ok(playground) = promise.await {
                    module.discard(&playground);
                }
                // The playground is down, or was never made: nothing calls them now.
                drop(callbacks);
            });
        }
    }
}

/// The two mounted editors, and the callbacks they hold. Dropping it takes them down.
pub(super) struct Mounted {
    handle: Handle,
    /// The playground calls them until it is disposed.
    _on_change: Closure<dyn FnMut()>,
    _on_markers: Closure<dyn FnMut(Array)>,
}

impl Mounted {
    pub(super) async fn new(
        url: &str,
        urls: &Urls<'_>,
        options: &Options<'_>,
        on_change: impl FnMut() + 'static,
        mut on_markers: impl FnMut(Vec<Marker>) + 'static,
    ) -> Result<Self, BridgeError> {
        let module: Module = load(url).await?.unchecked_into();
        let on_change = Closure::<dyn FnMut()>::new(on_change);
        let on_markers =
            Closure::<dyn FnMut(Array)>::new(move |raw: Array| on_markers(markers(&raw)));
        let cancel = Object::new();
        Reflect::set(&cancel, &JsValue::from_str("cancelled"), &JsValue::FALSE)
            .map_err(|thrown| engine(&thrown))?;
        let promise = module.mount(
            &object(&urls.entries())?,
            &object(&options.entries())?,
            &on_change,
            &on_markers,
            &cancel,
        );
        let mounting = Mounting {
            cancel,
            module,
            promise: promise.clone(),
            callbacks: Some((on_change, on_markers)),
        };
        let made = promise.await;
        let (on_change, on_markers) = mounting.finish().ok_or_else(|| {
            BridgeError::Engine("the mount was taken back before it ended".to_owned())
        })?;
        Ok(Self {
            handle: made.map_err(|thrown| engine(&thrown))?.unchecked_into(),
            _on_change: on_change,
            _on_markers: on_markers,
        })
    }

    pub(super) fn value(&self) -> String {
        self.handle.value()
    }

    pub(super) fn set_value(&self, doc: &str) -> Result<(), BridgeError> {
        self.handle.set_value(doc).map_err(|thrown| engine(&thrown))
    }

    pub(super) fn set_output(&self, text: &str) -> Result<(), BridgeError> {
        self.handle
            .set_output(text)
            .map_err(|thrown| engine(&thrown))
    }

    pub(super) async fn emit(&self) -> Result<String, BridgeError> {
        let text = self.handle.emit().await.map_err(|thrown| engine(&thrown))?;
        Ok(text.as_string().unwrap_or_default())
    }

    pub(super) fn set_theme(&self, theme: Theme) -> Result<(), BridgeError> {
        self.handle
            .set_theme(theme.name())
            .map_err(|thrown| engine(&thrown))
    }

    pub(super) fn layout(&self) -> Result<(), BridgeError> {
        self.handle.layout().map_err(|thrown| engine(&thrown))
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        // A drop has nowhere to report to, and a closed playground closes again to no effect.
        drop(self.handle.dispose());
    }
}
