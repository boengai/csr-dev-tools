//! How long the model's download may take, which is a bound on two things: the
//! wait for the server's next bytes, and the download as a whole. A response that
//! stays open, or one that trickles, would otherwise leave the removal pending
//! for good, with every later one waiting behind it, the page reloaded to
//! recover (#927). No browser type is in here, so the native tests run all of it.

/// The longest the download waits for the response, and then for each chunk of
/// it, in milliseconds.
pub(crate) const STALL_MS: u32 = 30_000;
/// The longest the whole download takes, whatever bytes keep arriving.
pub(crate) const TOTAL_MS: u32 = 300_000;

/// What the next wait of the download is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wait {
    /// For this many milliseconds, which end the download if they pass with
    /// nothing.
    For(u32, Cause),
    /// There is no time left.
    Over,
}

/// Which of the two bounds a wait is held to, and so what is said when it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    Stalled,
    TooSlow,
}

/// The next wait, `elapsed` milliseconds into the download.
pub(crate) fn next(elapsed: u32) -> Wait {
    match TOTAL_MS.checked_sub(elapsed) {
        None | Some(0) => Wait::Over,
        Some(left) if left < STALL_MS => Wait::For(left, Cause::TooSlow),
        Some(_) => Wait::For(STALL_MS, Cause::Stalled),
    }
}

/// Why the download ended, as the Tool shows it after "Failed to load the model:".
pub(crate) fn reason(cause: Cause) -> String {
    match cause {
        Cause::Stalled => format!("no data arrived for {} seconds", STALL_MS / 1000),
        Cause::TooSlow => format!("it took longer than {} minutes", TOTAL_MS / 60_000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_that_has_just_started_may_stall_for_thirty_seconds() {
        assert_eq!(next(0), Wait::For(30_000, Cause::Stalled));
        assert_eq!(next(100_000), Wait::For(30_000, Cause::Stalled));
    }

    #[test]
    fn near_the_end_the_wait_is_what_is_left_of_the_total() {
        assert_eq!(next(270_001), Wait::For(29_999, Cause::TooSlow));
        assert_eq!(next(299_000), Wait::For(1_000, Cause::TooSlow));
        assert_eq!(next(299_999), Wait::For(1, Cause::TooSlow));
    }

    /// Where the two bounds meet the stall one is the one named, so a response
    /// that stalls at the last moment is a stall.
    #[test]
    fn at_thirty_seconds_left_it_is_still_a_stall() {
        assert_eq!(next(270_000), Wait::For(30_000, Cause::Stalled));
    }

    #[test]
    fn at_five_minutes_there_is_no_wait() {
        assert_eq!(next(300_000), Wait::Over);
        assert_eq!(next(u32::MAX), Wait::Over);
    }

    #[test]
    fn each_cause_names_its_bound() {
        assert_eq!(reason(Cause::Stalled), "no data arrived for 30 seconds");
        assert_eq!(reason(Cause::TooSlow), "it took longer than 5 minutes");
    }
}
