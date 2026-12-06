//! The bridge on the browser: a module `Worker`, `postMessage` and
//! `setTimeout`. Nothing here decides anything; the rules are in
//! [`super::state`].

use std::rc::Rc;
use std::time::Duration;

use js_sys::{Array, Object, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{ErrorEvent, Event, MessageEvent, Worker, WorkerOptions, WorkerType};

use super::Payload;
use super::state::{self, Host, Reply, Sink, id_from_number};
use crate::Error;
use crate::reflect;
use crate::timers::Timeout;

/// Spawns the module worker whose entry is at one URL.
pub(super) struct WebHost {
    url: String,
}

impl WebHost {
    pub(super) fn new(url: String) -> Self {
        Self { url }
    }
}

/// A running worker, and the handlers that its events call. They are removed
/// before it is dropped: an event after that would call a freed closure.
pub(super) struct WebWorker {
    worker: Worker,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(Event)>,
    _on_message_error: Closure<dyn FnMut(Event)>,
}

impl Host for WebHost {
    type Worker = WebWorker;
    type Timer = Timeout;

    fn spawn(&self, generation: u64, sink: Sink) -> Result<WebWorker, Error> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker =
            Worker::new_with_options(&self.url, &options).map_err(Error::thrown("new Worker"))?;

        let on_message = {
            let sink = Rc::clone(&sink);
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                if let Some((id, reply)) = reply(&event.data()) {
                    sink(generation, state::Event::Message { id, reply });
                }
            })
        };
        let on_error = {
            let sink = Rc::clone(&sink);
            Closure::<dyn FnMut(Event)>::new(move |event: Event| {
                // The call gets the error, typed; the page needs no second report.
                event.prevent_default();
                let message = event
                    .dyn_ref::<ErrorEvent>()
                    .map_or_else(String::new, ErrorEvent::message);
                sink(generation, state::Event::Failure(message));
            })
        };
        let on_message_error = Closure::<dyn FnMut(Event)>::new(move |_: Event| {
            let message = "a message could not be deserialized".to_owned();
            sink(generation, state::Event::Failure(message));
        });
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        worker.set_onmessageerror(Some(on_message_error.as_ref().unchecked_ref()));
        Ok(WebWorker {
            worker,
            _on_message: on_message,
            _on_error: on_error,
            _on_message_error: on_message_error,
        })
    }

    fn post(&self, worker: &WebWorker, id: u32, payload: Payload) -> Result<(), Error> {
        let transfer = Array::new();
        let payload = match payload {
            Payload::Text(text) => JsValue::from_str(&text),
            Payload::Bytes(bytes) => {
                // A copy of its own, so the buffer can be moved, not copied again.
                let bytes = Uint8Array::from(bytes.as_slice());
                transfer.push(&bytes.buffer());
                bytes.into()
            }
        };
        let request = Object::new();
        reflect::set(&request, "id", &JsValue::from(id))?;
        reflect::set(&request, "payload", &payload)?;
        worker
            .worker
            .post_message_with_transfer(&request, &transfer)
            .map_err(Error::thrown("Worker.postMessage"))
    }

    fn terminate(&self, worker: WebWorker) {
        worker.worker.set_onmessage(None);
        worker.worker.set_onerror(None);
        worker.worker.set_onmessageerror(None);
        worker.worker.terminate();
    }

    fn timer(&self, after: Duration, fire: Box<dyn FnOnce()>) -> Result<Timeout, Error> {
        Timeout::start(after, fire)
    }
}

/// What a message from the worker is, or `None` for one that is not a reply to
/// a call: no numeric `id`, or a `progress` that is not a number.
fn reply(data: &JsValue) -> Option<(u32, Reply)> {
    let id = id_from_number(reflect::get(data, "id", "message.id").ok()?.as_f64()?)?;
    let has = |key: &str| Reflect::has(data, &key.into()).unwrap_or(false);
    let field = |key: &'static str| reflect::get(data, key, "message field").ok();
    // The order is `main`'s: a progress, then an error, then a result.
    let reply = if has("progress") {
        Reply::Progress(field("progress")?.as_f64()?)
    } else if has("error") {
        match field("error")?.as_string() {
            Some(message) => Reply::Error(message),
            None => Reply::Malformed("the worker's error is not text".to_owned()),
        }
    } else if has("result") {
        match payload(&field("result")?) {
            Some(payload) => Reply::Result(payload),
            None => Reply::Malformed("the worker's result is neither text nor bytes".to_owned()),
        }
    } else {
        Reply::Malformed("the worker's reply has no result".to_owned())
    };
    Some((id, reply))
}

fn payload(value: &JsValue) -> Option<Payload> {
    match value.as_string() {
        Some(text) => Some(Payload::Text(text)),
        None => value
            .dyn_ref::<Uint8Array>()
            .map(|bytes| Payload::Bytes(bytes.to_vec())),
    }
}
