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

// A build that compiles `warn!` out (`log`'s `max_level_off`, `max_level_error`
// and their `release_` forms, which features unify across the whole build)
// leaves the listener deaf, and a file lopdf could not decrypt is then written
// out, still encrypted, as a success. `release_*` only bites in a release
// build, which no debug test run catches, so the build refuses it.
const _: () = assert!(
    log::STATIC_MAX_LEVEL as usize >= LevelFilter::Warn as usize,
    "`log` compiles `warn!` out (a `max_level_*` feature), so logic-pdf-decrypt cannot hear lopdf fail to decrypt: ADR-0037"
);

/// What lopdf warned of during a load.
#[derive(Default)]
pub(crate) struct Report {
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
    const EMPTY: Report = Report {
        failed: BTreeSet::new(),
        unattributed: false,
        recovered_length: false,
        listening: false,
    };

    /// Whether everything lopdf decrypted came out.
    #[cfg(test)]
    pub(crate) fn decrypted_all(&self) -> bool {
        self.listening && !self.unattributed && self.failed.is_empty()
    }

    /// Whether the only objects it could not fully decrypt are in `allowed`.
    pub(crate) fn failed_only_in(&self, allowed: &BTreeSet<ObjectId>) -> bool {
        self.listening && !self.unattributed && self.failed.is_subset(allowed)
    }

    /// Whether it read a stream's data by another rule than its `/Length`.
    /// Also true when nothing could tell.
    pub(crate) fn recovered_length(&self) -> bool {
        !self.listening || self.recovered_length
    }
}

thread_local! {
    static REPORT: RefCell<Report> = const { RefCell::new(Report::EMPTY) };
}

/// `object (6, 0) could not be fully decrypted: ...` names `(6, 0)`.
fn failed_object(message: &str) -> Option<ObjectId> {
    let (numbers, rest) = message.strip_prefix("object (")?.split_once(')')?;
    rest.starts_with(DECRYPTION).then_some(())?;
    let (number, generation) = numbers.split_once(", ")?;
    Some((number.parse().ok()?, generation.parse().ok()?))
}

struct Listener;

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
pub(crate) fn watch<T>(load: impl FnOnce() -> T) -> (T, Report) {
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
    REPORT.replace(Report::default());
    let loaded = load();
    let mut report = REPORT.take();
    report.listening = listening;
    (loaded, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a load that logs this record is reported as. The record goes
    /// straight to the logger, so no macro level filters it.
    fn report_after(level: Level, target: &str, message: &str) -> Report {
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

    const WARNING: &str = "object (6, 0) could not be fully decrypted: bad padding";

    #[test]
    fn reads_the_object_a_warning_names() {
        assert_eq!(failed_object(WARNING), Some((6, 0)));
        assert_eq!(
            failed_object("object (12, 3) could not be fully decrypted: x"),
            Some((12, 3))
        );
        assert_eq!(failed_object("object 6 could not be fully decrypted"), None);
        assert_eq!(failed_object("object (6, 0) failed"), None);
        assert_eq!(
            failed_object("object (6 0) could not be fully decrypted"),
            None
        );
        assert_eq!(
            failed_object("object (a, 0) could not be fully decrypted"),
            None
        );
        assert_eq!(
            failed_object("object (6, b) could not be fully decrypted"),
            None
        );
        assert_eq!(
            failed_object("the object (6, 0) could not be fully decrypted"),
            None
        );
    }

    #[test]
    fn distrusts_a_load_after_lopdf_warns_of_a_failed_decryption() {
        for (level, target) in [(Level::Warn, "lopdf::reader"), (Level::Error, "lopdf")] {
            assert!(!report_after(level, target, WARNING).decrypted_all());
        }
        // The next load starts clean.
        assert!(watch(|| ()).1.decrypted_all());
    }

    #[test]
    fn ignores_every_other_record() {
        assert!(report_after(Level::Warn, "other::reader", WARNING).decrypted_all());
        assert!(report_after(Level::Info, "lopdf::reader", WARNING).decrypted_all());
        let other = report_after(Level::Warn, "lopdf::reader", "xref is broken");
        assert!(other.decrypted_all() && !other.recovered_length());
    }

    #[test]
    fn names_the_objects_that_failed_and_excuses_only_the_allowed() {
        let report = report_after(Level::Warn, "lopdf::reader", WARNING);
        assert!(report.failed_only_in(&BTreeSet::from([(6, 0)])));
        assert!(report.failed_only_in(&BTreeSet::from([(1, 0), (6, 0)])));
        assert!(!report.failed_only_in(&BTreeSet::new()));
        assert!(!report.failed_only_in(&BTreeSet::from([(7, 0)])));
        assert!(!report.failed_only_in(&BTreeSet::from([(6, 1)])));
        // A load with no failure is excused whatever is allowed.
        assert!(watch(|| ()).1.failed_only_in(&BTreeSet::new()));
    }

    #[test]
    fn distrusts_a_warning_that_names_no_object() {
        let report = report_after(
            Level::Warn,
            "lopdf::reader",
            "object 6 could not be fully decrypted",
        );
        assert!(!report.decrypted_all());
        assert!(!report.failed_only_in(&BTreeSet::from([(6, 0)])));
        assert!(!report.failed_only_in(&BTreeSet::new()));
    }

    #[test]
    fn hears_a_stream_read_past_a_wrong_length() {
        let report = report_after(
            Level::Warn,
            "lopdf::parser",
            "stream data at 9 is cut, using the recovered length",
        );
        assert!(report.recovered_length());
        // It is no failure to decrypt.
        assert!(report.decrypted_all());
        assert!(!watch(|| ()).1.recovered_length());
    }

    #[test]
    fn asks_for_warnings_and_returns_what_the_load_returned() {
        let (value, report) = watch(|| 7);
        assert_eq!(value, 7);
        assert!(report.decrypted_all());
        assert_eq!(log::max_level(), LevelFilter::Warn);
        let wants = |level, target| {
            log::logger().enabled(&Metadata::builder().level(level).target(target).build())
        };
        assert!(wants(Level::Warn, "lopdf::reader"));
        assert!(!wants(Level::Info, "lopdf::reader"));
        assert!(!wants(Level::Warn, "other::reader"));
    }
}
