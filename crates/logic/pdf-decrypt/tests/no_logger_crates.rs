//! The listener must be the only `log` logger in the process (ADR-0037), and
//! `tests/other_logger.rs` shows what a rival does: every encrypted file is
//! refused. This fails earlier, when a crate that installs a logger first
//! enters the lockfile, which `app` shares with this crate.

use std::fs;
use std::path::Path;

/// Crates whose job is to install a `log` logger, `tracing-log`'s `LogTracer`
/// among them (`dioxus-logger` sets only a `tracing` subscriber).
const LOGGER_CRATES: &[&str] = &[
    "console_log",
    "env_logger",
    "femme",
    "fern",
    "flexi_logger",
    "pretty_env_logger",
    "simple_logger",
    "stderrlog",
    "tracing-log",
    "wasm-logger",
];

#[test]
fn no_crate_that_installs_a_log_logger_is_in_the_lockfile() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cargo.lock");
    let lock = fs::read_to_string(lock).expect("the workspace's Cargo.lock");
    let found: Vec<&str> = LOGGER_CRATES
        .iter()
        .copied()
        .filter(|name| {
            lock.lines()
                .any(|line| line == format!("name = \"{name}\""))
        })
        .collect();
    assert!(
        found.is_empty(),
        "{found:?} install a `log` logger, and the listener must be the only one (ADR-0037)"
    );
}
