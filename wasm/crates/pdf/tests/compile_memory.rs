//! Memory held between compiles (#350).
//!
//! Typst memoizes layout through `comemo`, and nothing evicts that cache by
//! itself. A live preview recompiles on every edit, so before `compile`
//! evicted it, memory grew with every keystroke: 15 MiB to 99 MiB in 400
//! compiles of a 20-paragraph document, one edit apart. This runs alone in
//! its own process (its own test binary), so the resident-set size it reads
//! belongs to this test only.

use pdf::compile_markdown;

/// Resident set size in KiB, read from `/proc`.
#[cfg(target_os = "linux")]
fn rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmRSS:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn repeated_edits_do_not_grow_memory() {
    // 20 short paragraphs, the same each time but for one number.
    let compile = |edit: usize| {
        let md: String = (0..20)
            .map(|p| format!("Paragraph {p} edit {}.\n\n", if p == 3 { edit } else { 0 }))
            .collect();
        compile_markdown(&md).unwrap();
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
