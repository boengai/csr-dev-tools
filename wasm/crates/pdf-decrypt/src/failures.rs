//! When lopdf can't decrypt an object as it loads a file, it keeps the object,
//! that part of it still encrypted, loads the rest, and says so only in a log
//! warning (`reader.rs`, `load_encrypted_document`), naming the object. It
//! says as little when it takes a stream's data past a wrong `/Length`
//! (`parser/mod.rs`, `stream`). This listens for both.
//!
//! The warnings' wording belongs to the pinned lopdf version, and the crate's
//! tests fail if it changes. lopdf decrypts on the calling thread.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use log::{Level, LevelFilter, Log, Metadata, Record};
use lopdf::ObjectId;

const DECRYPTION: &str = " could not be fully decrypted";
const LENGTH: &str = "using the recovered length";

/// What lopdf warned of during a load.
#[derive(Default)]
pub struct Report {
    /// The objects it could not fully decrypt.
    failed: BTreeSet<ObjectId>,
    /// A decryption warning that names no object this could read.
    unattributed: bool,
    /// A stream whose data it read past a wrong `/Length`.
    recovered_length: bool,
    /// Whether this crate holds the process's logger. When another does, no
    /// warning reaches it, so nothing can be said to have gone well.
    listening: bool,
}

impl Report {
    /// Whether everything lopdf decrypted came out.
    #[cfg(test)]
    pub fn decrypted_all(&self) -> bool {
        self.listening && !self.unattributed && self.failed.is_empty()
    }

    /// Whether the only objects it could not fully decrypt are in `allowed`.
    pub fn failed_only_in(&self, allowed: &BTreeSet<ObjectId>) -> bool {
        self.listening && !self.unattributed && self.failed.is_subset(allowed)
    }

    /// Whether it read a stream's data by another rule than its `/Length`.
    /// Also true when nothing could tell.
    pub fn recovered_length(&self) -> bool {
        !self.listening || self.recovered_length
    }
}

thread_local! {
    static REPORT: RefCell<Report> = RefCell::new(Report::default());
}

/// `object (6, 0) could not be fully decrypted: ...` names `(6, 0)`.
fn failed_object(message: &str) -> Option<ObjectId> {
    let (numbers, rest) = message.strip_prefix("object (")?.split_once(')')?;
    rest.starts_with(DECRYPTION).then_some(())?;
    let (number, generation) = numbers.split_once(", ")?;
    Some((number.parse().ok()?, generation.parse().ok()?))
}

struct Listener;

static LISTENER: Listener = Listener;

impl Log for Listener {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Warn && metadata.target().starts_with("lopdf")
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let message = record.args().to_string();
        REPORT.with_borrow_mut(|report| {
            if message.contains(DECRYPTION) {
                match failed_object(&message) {
                    Some(id) => {
                        report.failed.insert(id);
                    }
                    None => report.unattributed = true,
                }
            }
            if message.contains(LENGTH) {
                report.recovered_length = true;
            }
        });
    }

    fn flush(&self) {}
}

/// Runs a lopdf load, and says what lopdf warned of.
pub fn watch<T>(load: impl FnOnce() -> T) -> (T, Report) {
    static LISTENING: OnceLock<bool> = OnceLock::new();
    let listening = *LISTENING.get_or_init(|| {
        let ours = log::set_logger(&LISTENER).is_ok();
        if ours {
            log::set_max_level(LevelFilter::Warn);
        }
        ours
    });
    REPORT.replace(Report::default());
    let loaded = load();
    let mut report = REPORT.take();
    report.listening = listening;
    (loaded, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_object_a_warning_names() {
        assert_eq!(
            failed_object("object (6, 0) could not be fully decrypted: bad padding"),
            Some((6, 0))
        );
        assert_eq!(
            failed_object("object (12, 3) could not be fully decrypted: x"),
            Some((12, 3))
        );
        assert_eq!(failed_object("object 6 could not be fully decrypted"), None);
        assert_eq!(failed_object("object (6, 0) failed"), None);
    }
}
