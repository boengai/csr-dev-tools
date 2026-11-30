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

thread_local! {
    static WARNED: Cell<bool> = const { Cell::new(false) };
}

struct Listener;

static LISTENER: Listener = Listener;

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
        let ours = log::set_logger(&LISTENER).is_ok();
        if ours {
            log::set_max_level(LevelFilter::Warn);
        }
        ours
    });
    WARNED.set(false);
    let loaded = load();
    (loaded, listening && !WARNED.get())
}
