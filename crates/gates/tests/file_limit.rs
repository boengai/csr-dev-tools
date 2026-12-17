//! The static host's per-file limit (docs/quality/gates.md → "Byte ceilings"
//! → "The per-file limit"): the byte check fails a build that holds a file
//! over it.

use std::path::Path;

use gates::file_limit::over_limit;

/// The file over the limit compresses to far under it: the raw size is judged.
#[test]
fn the_oversize_fixture_fails_on_the_one_file_over_the_limit() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/bytes/oversize.json");
    let findings = over_limit(&std::fs::read_to_string(path).unwrap()).unwrap();
    let found: Vec<(&str, &str)> = findings
        .iter()
        .map(|finding| (finding.rule, finding.at.as_str()))
        .collect();
    assert_eq!(found, vec![("file-limit", "assets/one-over-dxh0b.wasm")]);
}

#[test]
fn a_measurement_without_a_files_size_is_refused() {
    assert!(over_limit(r#"{"files": {"a": 1}, "pages": {}}"#).is_err());
    assert!(over_limit(r#"{"files": {"a": 1}, "raw": {}, "pages": {}}"#).is_err());
    assert!(over_limit(r#"{"raw": {}, "pages": {}}"#).is_err());
}
