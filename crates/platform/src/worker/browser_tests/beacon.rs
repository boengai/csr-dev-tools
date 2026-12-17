//! A worker that was terminated is silent: the stand-in calls out on a channel
//! 300 ms after a request, and a worker that was stopped never does.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::BroadcastChannel;

use super::{CallOptions, Payload, WorkerError, bridge, wait, within};

/// A worker's call-out, which a worker that was terminated cannot make.
struct Beacon {
    name: String,
    heard: Rc<Cell<bool>>,
    _channel: BroadcastChannel,
    _listener: Closure<dyn FnMut()>,
}

impl Beacon {
    fn listen(name: &str) -> Result<Self, JsValue> {
        let name = format!("worker-bridge-test-{name}");
        let channel = BroadcastChannel::new(&name)?;
        let heard = Rc::new(Cell::new(false));
        let flag = Rc::clone(&heard);
        let listener = Closure::<dyn FnMut()>::new(move || flag.set(true));
        channel.set_onmessage(Some(listener.as_ref().unchecked_ref()));
        Ok(Self {
            name,
            heard,
            _channel: channel,
            _listener: listener,
        })
    }

    /// The request that has the worker call out in 300 ms.
    fn request(&self) -> Payload {
        Payload::text(format!("beacon:{}", self.name))
    }

    /// Whether it called out, once it has had time to.
    async fn heard_in_time(&self) -> bool {
        wait(600).await;
        self.heard.get()
    }
}

#[wasm_bindgen_test]
async fn a_worker_that_is_left_alone_calls_out_which_is_how_the_next_tests_tell()
-> Result<(), JsValue> {
    let beacon = Beacon::listen("control")?;
    let bridge = bridge();
    let call = bridge.call(beacon.request(), CallOptions::new());
    assert!(beacon.heard_in_time().await);
    drop(call);
    Ok(())
}

#[wasm_bindgen_test]
async fn cancel_stops_the_worker_for_good() -> Result<(), JsValue> {
    let beacon = Beacon::listen("cancel")?;
    let bridge = bridge();
    let call = bridge.call(beacon.request(), within());
    bridge.cancel();
    assert_eq!(call.await, Err(WorkerError::Cancelled));
    assert!(!beacon.heard_in_time().await);
    Ok(())
}

#[wasm_bindgen_test]
async fn a_timeout_stops_the_worker_for_good() -> Result<(), JsValue> {
    let beacon = Beacon::listen("timeout")?;
    let bridge = bridge();
    let call = bridge.call(
        beacon.request(),
        CallOptions::new().timeout(Duration::from_millis(100)),
    );
    assert_eq!(call.await, Err(WorkerError::TimedOut));
    assert!(!beacon.heard_in_time().await);
    Ok(())
}

#[wasm_bindgen_test]
async fn dropping_the_bridge_stops_the_worker_for_good() -> Result<(), JsValue> {
    let beacon = Beacon::listen("drop")?;
    let bridge = bridge();
    let call = bridge.call(beacon.request(), within());
    drop(bridge);
    assert_eq!(call.await, Err(WorkerError::Cancelled));
    assert!(!beacon.heard_in_time().await);
    Ok(())
}
