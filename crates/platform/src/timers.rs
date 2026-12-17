//! Timers. `std::thread::sleep` and `Instant::now` trap on wasm32, so
//! waiting goes through here.

use std::time::Duration;

use crate::Error;

/// A pending `setTimeout`. Dropping it before it fires cancels it.
#[must_use = "dropping a Timeout cancels it at once"]
pub struct Timeout {
    #[cfg(target_arch = "wasm32")]
    id: i32,
    #[cfg(target_arch = "wasm32")]
    _callback: wasm_bindgen::closure::Closure<dyn FnMut()>,
    #[cfg(not(target_arch = "wasm32"))]
    _host: (),
}

impl Timeout {
    /// Calls `callback` once, after `delay`. A delay above `i32::MAX`
    /// milliseconds (about 24 days) is cut to it, as `setTimeout` takes no more.
    pub fn start(delay: Duration, callback: impl FnOnce() + 'static) -> Result<Self, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use wasm_bindgen::closure::Closure;
            let callback = Closure::once(callback);
            let id = crate::globals::window()?
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    callback.as_ref().unchecked_ref(),
                    i32::try_from(delay.as_millis()).unwrap_or(i32::MAX),
                )
                .map_err(Error::thrown("setTimeout"))?;
            Ok(Self {
                id,
                _callback: callback,
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (delay, callback);
            Err(Error::Unsupported)
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Timeout {
    fn drop(&mut self) {
        // Clearing a timeout that already fired does nothing.
        if let Some(window) = web_sys::window() {
            window.clear_timeout_with_handle(self.id);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_is_unsupported_on_the_host() {
        assert!(
            Timeout::start(Duration::from_millis(10), || {})
                .is_err_and(|e| e == Error::Unsupported)
        );
    }
}
