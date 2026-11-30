//! The page's monotonic clock. `std::time::Instant::now` panics on wasm32,
//! so measuring how long something took goes through here.

use std::time::Duration;

use crate::Error;

/// The time since the page's time origin (`performance.now()`). It never
/// goes back, so the difference between two readings is how long the page
/// ran between them, whatever the wall clock does. It is not wall time: in
/// some browsers it stands still while the computer sleeps, and browsers
/// round it, to 0.1 ms or coarser. It is a plain `Duration`, so code that
/// keeps time can be tested with made-up readings.
pub fn now() -> Result<Duration, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let performance = crate::globals::window()?
            .performance()
            .ok_or(Error::Unsupported)?;
        Ok(from_millis(performance.now()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::Unsupported)
    }
}

/// Milliseconds as the browser gives them, a float, to a `Duration`. Nothing
/// the browser returns can make this panic: below zero or not a number is
/// zero, and too large for a `Duration` is the largest one.
#[cfg(any(target_arch = "wasm32", test))]
fn from_millis(millis: f64) -> Duration {
    if millis.is_nan() || millis <= 0.0 {
        return Duration::ZERO;
    }
    Duration::try_from_secs_f64(millis / 1000.0).unwrap_or(Duration::MAX)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_clock_is_unsupported_on_the_host() {
        assert_eq!(now(), Err(Error::Unsupported));
    }

    #[test]
    fn whole_and_fractional_milliseconds_convert() {
        assert_eq!(from_millis(1500.0), Duration::from_millis(1500));
        assert_eq!(from_millis(0.1), Duration::from_micros(100));
        assert_eq!(from_millis(2.5), Duration::from_micros(2500));
    }

    #[test]
    fn zero_negative_and_not_a_number_are_zero() {
        assert_eq!(from_millis(0.0), Duration::ZERO);
        assert_eq!(from_millis(-0.0), Duration::ZERO);
        assert_eq!(from_millis(-5.0), Duration::ZERO);
        assert_eq!(from_millis(f64::NEG_INFINITY), Duration::ZERO);
        assert_eq!(from_millis(f64::NAN), Duration::ZERO);
    }

    #[test]
    fn too_large_for_a_duration_is_the_largest_one() {
        assert_eq!(from_millis(f64::INFINITY), Duration::MAX);
        assert_eq!(from_millis(1e300), Duration::MAX);
    }
}
