//! When lopdf can't decrypt an object as it loads a file, it keeps the object,
//! that part of it still encrypted, loads the rest, and says so only in a log
//! warning (`reader.rs`, `load_encrypted_document`). This listens for it.
//!
//! The warning's wording belongs to the pinned lopdf version, and the crate's
//! tests fail if it changes. lopdf decrypts on the calling thread.

use std::cell::Cell;
use std::sync::OnceLock;

use log::{Level, LevelFilter, Log, Metadata, Record};

const WARNING: &str = "could not be fully decrypted";

// A build that compiles `warn!` out (`log`'s `max_level_off`, `max_level_error`
// and their `release_` forms, which features unify across the whole build)
// leaves the listener deaf, and a file lopdf could not decrypt is then written
// out, still encrypted, as a success. `release_*` only bites in a release
// build, which no debug test run catches, so the build refuses it.
const _: () = assert!(
    log::STATIC_MAX_LEVEL as usize >= LevelFilter::Warn as usize,
    "`log` compiles `warn!` out (a `max_level_*` feature), so logic-pdf-decrypt cannot hear lopdf fail to decrypt: ADR-0037"
);

thread_local! {
    static WARNED: Cell<bool> = const { Cell::new(false) };
}

struct Listener;

impl Log for Listener {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Warn && metadata.target().starts_with("lopdf")
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) && record.args().to_string().contains(WARNING) {
            WARNED.set(true);
        }
    }

    fn flush(&self) {}
}

/// Runs a lopdf load, and says whether all it decrypted came out. `false` too
/// when another logger holds the process, since then there is no telling.
pub(crate) fn watch<T>(load: impl FnOnce() -> T) -> (T, bool) {
    static LISTENING: OnceLock<bool> = OnceLock::new();
    let listening = *LISTENING.get_or_init(|| {
        // Leaked, not a `static`: a zero-sized static is a data symbol of no size,
        // and dx's wasm-split fails the build on one that only a split module
        // uses ("Failed to find data symbol"). Boxing a zero-sized value takes
        // no memory.
        let ours = log::set_logger(Box::leak(Box::new(Listener))).is_ok();
        if ours {
            log::set_max_level(LevelFilter::Warn);
        }
        ours
    });
    WARNED.set(false);
    let loaded = load();
    (loaded, listening && !WARNED.get())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a load that logs this record still counts as fully decrypted.
    /// The record goes straight to the logger, so no macro level filters it.
    fn trusted_after(level: Level, target: &str, message: &str) -> bool {
        watch(|| {
            log::logger().log(
                &Record::builder()
                    .level(level)
                    .target(target)
                    .args(format_args!("{message}"))
                    .build(),
            );
        })
        .1
    }

    #[test]
    fn distrusts_a_load_after_lopdf_warns_of_a_failed_decryption() {
        let warning = "object (6, 0) could not be fully decrypted: bad padding";
        assert!(!trusted_after(Level::Warn, "lopdf::reader", warning));
        assert!(!trusted_after(Level::Error, "lopdf", warning));
        // The next load starts clean.
        assert!(watch(|| ()).1);
    }

    #[test]
    fn ignores_every_other_record() {
        let warning = "object (6, 0) could not be fully decrypted: bad padding";
        assert!(trusted_after(Level::Warn, "other::reader", warning));
        assert!(trusted_after(Level::Info, "lopdf::reader", warning));
        assert!(trusted_after(
            Level::Warn,
            "lopdf::reader",
            "xref is broken"
        ));
    }

    #[test]
    fn asks_for_warnings_and_returns_what_the_load_returned() {
        assert_eq!(watch(|| 7), (7, true));
        assert_eq!(log::max_level(), LevelFilter::Warn);
        let wants = |level, target| {
            log::logger().enabled(&Metadata::builder().level(level).target(target).build())
        };
        assert!(wants(Level::Warn, "lopdf::reader"));
        assert!(!wants(Level::Info, "lopdf::reader"));
        assert!(!wants(Level::Warn, "other::reader"));
    }
}
