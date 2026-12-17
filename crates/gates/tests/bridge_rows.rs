//! A bridge's row in the byte check (docs/quality/gates.md → "Byte
//! ceilings"): the files it ships make one row, which its own PR adds.

use std::path::Path;

use gates::bytes::{Build, Rows, rows};
use gates::ceiling_rows::check_ceiling_rows;
use gates::pr_kind::{Kind, parse_title};

fn row_set(pairs: &[(&str, u64)]) -> Rows {
    pairs
        .iter()
        .map(|(key, bytes)| ((*key).to_owned(), *bytes))
        .collect()
}

fn ats(findings: &[gates::Finding]) -> Vec<String> {
    findings.iter().map(|finding| finding.at.clone()).collect()
}

fn kind(title: &str) -> Result<Kind, gates::Finding> {
    parse_title(title)
}

#[test]
fn a_bridge_s_files_share_its_row() {
    // The fixture also ships three licences files. No page loads one, so none
    // counts in a row or is a finding, hashed or not.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/bytes/bridges.json");
    let build = Build::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let (rows, findings) = rows(&build);
    assert_eq!(
        rows,
        row_set(&[
            ("bridge:codemirror", 1000),
            // A bridge of its own: CodeMirror's second bundle.
            ("bridge:codemirror-lang", 2000),
            // Its module, and the worker, stylesheet and wasm it ships.
            ("bridge:monaco", 77),
            ("bridge:pdfjs", 15),
            ("page:/", 101),
            ("wasm:main", 100),
        ])
    );
    assert_eq!(
        ats(&findings),
        vec![
            "assets/bridge--dxh0e.js",
            // `-dxh` is dx's hash only when hex of at most 16 digits follows.
            "assets/bridge-nothex-dxhzz.js",
            // Two builds of one file: a stale one is left in the output.
            "assets/bridge-pdfjs-dxhbbbb.js",
            "assets/bridge-toolong-dxh01234567890123456.js",
            "assets/bridge-unhashed.js",
            "assets/stray-bridge-dxh0123456789abcdef.js",
            "bridge-outside-assets-dxh0f.js",
        ]
    );
}

#[test]
fn a_bridge_pr_adds_only_its_own_row() {
    let base = row_set(&[("bridge:probe", 100), ("wasm:main", 100)]);
    let head = row_set(&[
        ("bridge:probe", 100),
        ("wasm:main", 100),
        ("bridge:codemirror", 100),
    ]);
    let bridge = kind("bridge(codemirror): the CodeMirror bridge").unwrap();
    assert_eq!(check_ceiling_rows(&bridge, &[], &base, &head), Vec::new());

    // Another bridge's row, and a raised or removed one, stay a `gates` PR's.
    let head = row_set(&[
        ("bridge:probe", 101),
        ("bridge:codemirror-lang", 100),
        ("page:/tools/codemirror", 100),
    ]);
    let mut found = ats(&check_ceiling_rows(&bridge, &[], &base, &head));
    found.sort();
    assert_eq!(
        found,
        vec![
            "bridge:codemirror-lang",
            "bridge:probe",
            "page:/tools/codemirror",
            "wasm:main"
        ]
    );

    // No other foundation PR adds a bridge's row, whatever its part is called.
    let ui = kind("ui(codemirror): x").unwrap();
    let head = row_set(&[("bridge:codemirror", 100)]);
    assert_eq!(
        ats(&check_ceiling_rows(&ui, &[], &Rows::new(), &head)),
        vec!["bridge:codemirror"]
    );
}
