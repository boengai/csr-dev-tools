//! The Dioxus spec filter holds one line per ported Tool
//! (`docs/quality/gates.md` → "The Dioxus spec filter"), so no ported Tool
//! skips its parity checks.
//!
//! `GATES_SPEC_FILTER` is a file holding the filter as
//! `scripts/spec-filter.mjs` prints it, and `GATES_PORTED_LIST` the
//! ported-Tool list it is held to. `scripts/check-spec-filter.sh` sets both.
//! The check that reads them is `#[ignore]`d so a plain `cargo test` skips it;
//! a missing variable fails.

use std::collections::BTreeSet;
use std::path::Path;

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};
use gates::spec_filter::{check_spec_filter, parse_spec_filter};

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

/// One Tool as the filter holds it when nothing is wrong: its row as Node
/// evaluates it, and its entry as the source spells it.
fn tool(key: &str, line: usize) -> (String, String) {
    (
        format!(
            r#"{{"tool":"{key}","testMatch":["a.spec.ts"],"grep":{{"source":"A","flags":""}}}}"#
        ),
        format!(r#"{{"tool":"{key}","line":{line},"alone":true}}"#),
    )
}

fn printed(rows: &[String], entries: &[String]) -> String {
    format!(
        r#"{{"rows":[{}],"entries":[{}],"outside":[]}}"#,
        rows.join(","),
        entries.join(",")
    )
}

fn filter_of(keys: &[&str]) -> String {
    let (rows, entries): (Vec<String>, Vec<String>) = keys
        .iter()
        .enumerate()
        .map(|(index, key)| tool(key, index + 1))
        .unzip();
    printed(&rows, &entries)
}

/// The findings, as the report prints them, against the one journey file
/// `a.spec.ts`.
fn report(ported: &[&str], json: &str) -> Vec<String> {
    let filter = match parse_spec_filter(json) {
        Ok(filter) => filter,
        Err(error) => return vec![error],
    };
    check_spec_filter(&set(ported), &filter, &set(&["a.spec.ts"]))
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_filter_the_reader_cannot_read_fails() {
    for json in [
        "",
        "[]",
        "{}",
        r#"{"rows":[]}"#,
        r#"{"rows":{},"entries":[],"outside":[]}"#,
        r#"{"rows":[{"tool":1,"testMatch":[],"grep":null}],"entries":[],"outside":[]}"#,
        r#"{"rows":[{"tool":"a","testMatch":[1],"grep":null}],"entries":[],"outside":[]}"#,
        r#"{"rows":[{"tool":"a","testMatch":[],"grep":{"flags":""}}],"entries":[],"outside":[]}"#,
        r#"{"rows":[],"entries":[{"tool":"a","alone":true}],"outside":[]}"#,
        r#"{"rows":[],"entries":[]}"#,
        r#"{"rows":[],"entries":[],"outside":["1"]}"#,
    ] {
        assert!(parse_spec_filter(json).is_err(), "read {json:?}");
    }
}

#[test]
fn a_filter_with_one_line_per_ported_tool_passes() {
    assert_eq!(report(&[], &filter_of(&[])), Vec::<String>::new());
    assert_eq!(
        report(&["alpha", "beta"], &filter_of(&["alpha", "beta"])),
        Vec::<String>::new()
    );
}

#[test]
fn the_spec_filter_must_list_the_ported_tools() {
    assert_eq!(
        report(&["hash-generator"], &filter_of(&["uuid-generator"])),
        vec![
            "[spec-filter] hash-generator: is ported but has no line in the Dioxus spec filter, so its parity checks never run",
            "[spec-filter] uuid-generator: has a line in the Dioxus spec filter but is not in the ported-Tool list",
        ]
    );
}

#[test]
fn the_lines_must_be_sorted_by_tool() {
    assert_eq!(
        report(&["alpha", "beta"], &filter_of(&["beta", "alpha"])),
        vec![
            "[spec-filter] e2e/parity/dioxus-filter.ts:2: alpha comes after beta: keep the lines sorted by Tool",
        ]
    );
}

/// Node keeps one value for a key written twice, so only the source shows it.
#[test]
fn a_tool_has_one_line_only() {
    let (row, first) = tool("alpha", 1);
    let (_, second) = tool("alpha", 2);
    assert_eq!(
        report(&["alpha"], &printed(&[row], &[first, second])),
        vec!["[spec-filter] e2e/parity/dioxus-filter.ts:2: alpha has two lines; the first is lost"]
    );
}

#[test]
fn each_entry_is_a_line_of_its_own() {
    let (row, entry) = tool("alpha", 3);
    let entry = entry.replace(r#""alone":true"#, r#""alone":false"#);
    assert_eq!(
        report(&["alpha"], &printed(&[row], &[entry])),
        vec![
            "[spec-filter] e2e/parity/dioxus-filter.ts:3: alpha's entry must be one line, holding nothing else",
        ]
    );
}

/// A spread, say, could hide a Tool's line from the rules above.
#[test]
fn only_a_tool_entry_may_be_in_the_object() {
    let spread = r#"{"tool":null,"line":4,"alone":true}"#.to_owned();
    assert_eq!(
        report(&[], &printed(&[], &[spread])),
        vec![
            "[spec-filter] e2e/parity/dioxus-filter.ts:4: only a `'<tool>': { grep, testMatch }` entry may be in JOURNEYS",
        ]
    );
}

#[test]
fn nothing_outside_the_object_may_add_or_remove_a_tool() {
    let (alpha_row, alpha) = tool("alpha", 1);
    let (beta_row, beta) = tool("beta", 2);
    let added = printed(&[alpha_row.clone(), beta_row], std::slice::from_ref(&alpha));
    let removed = printed(&[alpha_row], &[alpha, beta]);
    assert_eq!(
        report(&["alpha", "beta"], &added),
        vec![
            "[spec-filter] beta: JOURNEYS holds it, but no line of the object does: write it as its own line",
        ]
    );
    assert_eq!(
        report(&["alpha"], &removed),
        vec![
            "[spec-filter] beta: has a line, but JOURNEYS does not hold it: something changes JOURNEYS after the object",
        ]
    );
}

/// A later write could give a Tool another pattern than its line, and the keys
/// would still match.
#[test]
fn the_filter_holds_no_other_code() {
    let json = filter_of(&["alpha"]).replace(r#""outside":[]"#, r#""outside":[7,9]"#);
    assert_eq!(
        report(&["alpha"], &json),
        vec![
            "[spec-filter] e2e/parity/dioxus-filter.ts:7: only `import type` lines and the `export const JOURNEYS` object may be in the filter: other code could change what a line says",
            "[spec-filter] e2e/parity/dioxus-filter.ts:9: only `import type` lines and the `export const JOURNEYS` object may be in the filter: other code could change what a line says",
        ]
    );
}

/// The report for `alpha` alone, with its row's fields as given.
fn row_report(test_match: &str, grep: &str) -> Vec<String> {
    let row = format!(r#"{{"tool":"alpha","testMatch":{test_match},"grep":{grep}}}"#);
    report(&["alpha"], &printed(&[row], &[tool("alpha", 1).1]))
}

#[test]
fn each_line_names_journey_spec_files() {
    let grep = r#"{"source":"A","flags":""}"#;
    assert_eq!(
        row_report("[]", grep),
        vec!["[spec-filter] alpha: names no spec file in testMatch, so none of its journeys run"]
    );
    // A misspelt name, and a glob: the combined filter matches names as written.
    assert_eq!(
        row_report(r#"["a.spec.ts","tex.spec.ts","*.spec.ts"]"#, grep),
        vec![
            "[spec-filter] alpha: tex.spec.ts is not a spec file in e2e/ that `journeys` runs",
            "[spec-filter] alpha: *.spec.ts is not a spec file in e2e/ that `journeys` runs",
        ]
    );
}

#[test]
fn each_line_has_a_grep_without_flags() {
    assert_eq!(
        row_report(r#"["a.spec.ts"]"#, "null"),
        vec!["[spec-filter] alpha: needs a RegExp as its grep, to pick its own journeys"]
    );
    assert_eq!(
        row_report(r#"["a.spec.ts"]"#, r#"{"source":"a","flags":"i"}"#),
        vec![
            "[spec-filter] alpha: grep has the flags `i`, which the combined filter drops: write the pattern without them",
        ]
    );
}

/// Combining puts each line's pattern after the groups of the lines before it.
#[test]
fn a_grep_has_no_backreference() {
    // As the pattern is written: a JSON string spells each backslash twice.
    let report = |source: &str| {
        let grep = format!(
            r#"{{"source":"{}","flags":""}}"#,
            source.replace('\\', r"\\")
        );
        row_report(r#"["a.spec.ts"]"#, &grep)
    };
    for source in [r"(a)\1", r"(a)(b)\9x", r"(?<n>a)\k<n>", r"(a)\\\1"] {
        assert_eq!(
            report(source),
            vec![
                "[spec-filter] alpha: grep has a backreference, which can point at another line's group once the lines are combined: write the pattern without one",
            ],
            "{source}"
        );
    }
    // No backslash, other escapes, and a `1` or `k` after an escaped backslash.
    for source in ["a1k", r"\d1\.k\0", r"a\\1", r"a\\k", r"(a)(?<n>b)"] {
        assert_eq!(report(source), Vec::<String>::new(), "{source}");
    }
}

/// What `journeys` never runs (`testIgnore`, `e2e/parity/config.ts`) is no
/// journey file, so a line naming it would select nothing.
#[test]
fn the_journey_files_are_the_specs_journeys_can_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = gates::tree::journey_files(&root).unwrap();
    assert!(files.contains("text-tools.spec.ts"));
    assert!(files.contains("platform/home.spec.ts"));
    for file in [
        "persistence.spec.ts",
        "parity/a11y.spec.ts",
        "parity/config.ts",
    ] {
        assert!(!files.contains(file), "{file} is not a journey file");
    }
}

/// The filter decides which journeys run, but how its lines become the run's
/// filter decides what CI accepts, so only a `gates` PR changes that.
#[test]
fn a_port_changes_the_filter_but_not_how_it_is_combined() {
    let rules = |title: &str, path: &str| -> Vec<&str> {
        let kind = parse_title(title).unwrap();
        let files = [ChangedFile::new(path, 1, 0)];
        check_paths(&kind, &files, &PathContext::default())
            .iter()
            .map(|finding| finding.rule)
            .collect()
    };
    let port = "port(hash-generator): x";
    assert_eq!(
        rules(port, "e2e/parity/dioxus-filter.ts"),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules(port, "e2e/parity/dioxus-journeys.ts"),
        vec!["gate-file-mixing"]
    );
    assert_eq!(
        rules("gates: x", "e2e/parity/dioxus-journeys.ts"),
        Vec::<&str>::new()
    );
}

#[test]
#[ignore = "scripts/check-spec-filter.sh runs it with the filter Node printed"]
fn spec_filter() {
    let file = |name: &str| {
        let path = std::env::var(name)
            .map_err(|_| format!("{name} is not set; check-spec-filter.sh sets it"))
            .unwrap();
        std::fs::read_to_string(path).unwrap()
    };
    let filter = parse_spec_filter(&file("GATES_SPEC_FILTER")).unwrap();
    let ported = gates::registry::parse_ported_list(&file("GATES_PORTED_LIST")).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let journeys = gates::tree::journey_files(&root).unwrap();
    let report: Vec<String> = check_spec_filter(&ported, &filter, &journeys)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}
