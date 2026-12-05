//! A worker's row in the byte check (docs/quality/gates.md → "Byte ceilings",
//! ADR-0040 §6): the files of its `assets/worker-<name>-dxh<hex>/` folder make
//! one row, a folder holds exactly its worker's files, and a `worker(<name>)`
//! PR adds its own row.

use std::path::Path;

use gates::bytes::{Build, Rows, check_ceilings, rows};
use gates::ceiling_rows::check_ceiling_rows;
use gates::pr_kind::{Kind, parse_title};
use gates::worker_files::{expected_files, row_key};

fn row_set(pairs: &[(&str, u64)]) -> Rows {
    pairs
        .iter()
        .map(|(key, bytes)| ((*key).to_owned(), *bytes))
        .collect()
}

fn ats(findings: &[gates::Finding]) -> Vec<String> {
    let mut at: Vec<String> = findings.iter().map(|finding| finding.at.clone()).collect();
    at.sort();
    at
}

fn kind(title: &str) -> Result<Kind, gates::Finding> {
    parse_title(title)
}

#[test]
fn a_worker_folder_makes_one_row_and_holds_exactly_its_files() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/bytes/workers.json");
    let build = Build::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let (rows, findings) = rows(&build);
    assert_eq!(
        rows,
        row_set(&[
            // entry.js, bcrypt.js and bcrypt_bg.wasm.
            ("worker:bcrypt", 57),
            // A kebab-case name keeps its dash in the file names.
            ("worker:bg-removal", 81),
            // Both folders count, so a stale second build still fails below.
            ("worker:pdf", 93),
            // The regex worker's one file, and the extra one it holds.
            ("worker:regex", 29),
            ("worker:typst", 42),
            ("worker:zip", 39),
            ("page:/", 101),
            ("wasm:main", 100),
        ])
    );
    let found = ats(&findings);
    assert_eq!(
        found,
        vec![
            // Not a worker folder: no name, no hash, or outside `assets/`.
            "assets/worker--dxh01/entry.js",
            "assets/worker-bcrypt/entry.js",
            // A worker file that is no folder stays a stray.
            "assets/worker-dxh0123456789abcdef.mjs",
            // The hash is hex.
            "assets/worker-nohex-dxhxyz/entry.js",
            // The regex worker holds entry.js and nothing else.
            "assets/worker-regex-dxh0b/regex.js",
            // Not at the folder's top, and not a file of the worker.
            "assets/worker-typst-dxh0c/sub/typst_bg.wasm",
            "assets/worker-typst-dxh0c/typst.d.ts",
            // Two builds of one worker.
            "worker-bcrypt-dxh0123456789abcdef/entry.js",
            "worker:pdf",
            // typst_bg.wasm is missing, and so is entry.js of zip.
            "worker:typst",
            "worker:zip",
        ]
    );
    let missing: Vec<&str> = findings
        .iter()
        .filter(|finding| finding.message.contains("holds no"))
        .map(|finding| finding.message.as_str())
        .collect();
    assert_eq!(missing.len(), 2);
    assert!(missing.iter().any(|m| m.contains("typst_bg.wasm")));
    assert!(missing.iter().any(|m| m.contains("entry.js")));
}

#[test]
fn a_worker_folder_without_a_wasm_cannot_pass_under_its_ceiling() {
    let json = r#"{"files": {"index.html": 1, "assets/app_bg-dxh0123.wasm": 100,
        "assets/worker-bcrypt-dxh0a/entry.js": 3, "assets/worker-bcrypt-dxh0a/bcrypt.js": 4},
        "pages": {"/": ["index.html"]}}"#;
    let (rows, findings) = rows(&Build::from_json(json).unwrap());
    // 7 B is far under any ceiling, so only the missing file stops it.
    assert_eq!(rows.get("worker:bcrypt"), Some(&7));
    assert_eq!(ats(&findings), vec!["worker:bcrypt"]);
}

#[test]
fn the_expected_files_follow_the_worker_s_kind() {
    assert_eq!(expected_files("regex"), vec!["entry.js"]);
    assert_eq!(
        expected_files("bcrypt"),
        vec!["entry.js", "bcrypt.js", "bcrypt_bg.wasm"]
    );
    assert_eq!(
        expected_files("bg-removal"),
        vec!["entry.js", "bg-removal.js", "bg-removal_bg.wasm"]
    );
    assert_eq!(row_key("bg-removal"), "worker:bg-removal");
}

#[test]
fn a_worker_row_needs_its_ceiling_and_obeys_the_two_percent_rule() {
    let head = row_set(&[("worker:bcrypt", 103), ("worker:typst", 10)]);
    let base = row_set(&[("worker:bcrypt", 100)]);
    let ceilings = row_set(&[("worker:bcrypt", 200)]);
    let findings = check_ceilings(&head, Some(&base), &ceilings);
    // bcrypt jumped 3%; typst has no ceiling.
    assert_eq!(ats(&findings), vec!["worker:bcrypt", "worker:typst"]);
    assert_eq!(findings[0].rule, "bytes-jump");
    assert_eq!(findings[1].rule, "bytes");
}

#[test]
fn a_worker_pr_adds_only_its_own_row() {
    let base = row_set(&[("bridge:probe", 100), ("wasm:main", 100)]);
    let head = row_set(&[
        ("bridge:probe", 100),
        ("wasm:main", 100),
        ("worker:bcrypt", 100),
    ]);
    let worker = kind("worker(bcrypt): the bcrypt worker").unwrap();
    assert_eq!(check_ceiling_rows(&worker, &[], &base, &head), Vec::new());

    // Another worker's row, a raised or removed row and a Tool's row stay a `gates` PR's.
    let head = row_set(&[
        ("bridge:probe", 101),
        ("worker:typst", 100),
        ("page:/tools/bcrypt", 100),
    ]);
    assert_eq!(
        ats(&check_ceiling_rows(&worker, &[], &base, &head)),
        vec![
            "bridge:probe",
            "page:/tools/bcrypt",
            "wasm:main",
            "worker:typst"
        ]
    );
}

#[test]
fn no_other_pr_adds_a_worker_row() {
    let head = row_set(&[("worker:regex", 100)]);
    for title in [
        "bridge(regex): x",
        "ui(regex): x",
        "port(regex-tester): x",
        "platform(worker): x",
    ] {
        assert_eq!(
            ats(&check_ceiling_rows(
                &kind(title).unwrap(),
                &[],
                &Rows::new(),
                &head
            )),
            vec!["worker:regex"],
            "{title}"
        );
    }
    assert_eq!(
        check_ceiling_rows(&Kind::Gates, &[], &Rows::new(), &head),
        Vec::new()
    );
}
