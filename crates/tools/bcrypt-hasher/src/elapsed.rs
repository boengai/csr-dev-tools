//! The seconds a run has taken so far, as `main`'s `useElapsedTimer`: ticking
//! every 100 ms while it runs, and zero when it does not.

use std::time::Duration;

use dioxus::prelude::*;
use platform::clock;
use platform::timers::Timeout;

const TICK: Duration = Duration::from_millis(100);

/// The seconds since `running` became true, which a new run starts again from
/// zero. The host has no timers, so there it stays zero.
pub(crate) fn use_elapsed(running: Signal<bool>) -> Signal<f64> {
    let mut seconds = use_signal(|| 0.0);
    let mut timer = use_signal(|| None::<Timeout>);
    use_effect(move || {
        seconds.set(0.0);
        if running() {
            arm(clock::now().ok(), seconds, timer);
        } else {
            timer.set(None);
        }
    });
    seconds
}

/// Reads the clock after a tick, and asks for the next. Replacing the timer
/// cancels the one before it.
fn arm(start: Option<Duration>, mut seconds: Signal<f64>, mut timer: Signal<Option<Timeout>>) {
    let next = Timeout::start(TICK, move || {
        if let (Some(start), Ok(now)) = (start, clock::now()) {
            seconds.set(now.saturating_sub(start).as_secs_f64());
        }
        arm(start, seconds, timer);
    });
    timer.set(next.ok());
}
