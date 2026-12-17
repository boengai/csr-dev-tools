//! Memory held between compiles (#350).
//!
//! Typst memoizes layout through `comemo`, and nothing evicts that cache by
//! itself. A live preview recompiles on every edit, so before `compile`
//! evicted it, memory grew with every keystroke: 15 MiB to 99 MiB in 400
//! compiles of a 20-paragraph document, one edit apart. This runs alone in
//! its own process (its own test binary), so the resident-set size it reads
//! belongs to this test only.

// It reads `/proc`.
#![cfg(target_os = "linux")]

use std::fmt::Write as _;

use logic_pdf::compile_markdown;

/// Resident set size in KiB, read from `/proc`.
fn rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status")
        .unwrap_or_else(|error| unreachable!("{error}"));
    let kib = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|kib| kib.parse().ok());
    kib.unwrap_or_else(|| unreachable!("no VmRSS in {status}"))
}

#[test]
fn repeated_edits_do_not_grow_memory() {
    // 20 short paragraphs, the same each time but for one number.
    let compile = |edit: usize| {
        let mut md = String::new();
        for paragraph in 0..20 {
            let number = if paragraph == 3 { edit } else { 0 };
            writeln!(md, "Paragraph {paragraph} edit {number}.\n")
                .unwrap_or_else(|error| unreachable!("{error}"));
        }
        compile_markdown(&md).unwrap_or_else(|error| unreachable!("{error}"));
    };

    // Let the cache and the allocator reach a steady state first.
    for edit in 0..100 {
        compile(edit);
    }
    let before = rss_kib();
    for edit in 100..400 {
        compile(edit);
    }
    let grown = rss_kib().saturating_sub(before);

    // Unbounded, 300 more compiles added about 33 MiB. Allow 8 MiB of noise.
    assert!(
        grown < 8 * 1024,
        "memory grew by {} MiB over 300 compiles",
        grown / 1024
    );
}
