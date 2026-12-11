//! Which PR may change the perf harness's model of the static host
//! (`docs/quality/gates.md` → "Gate files"). Its answers are what a local run
//! takes for the host's, so it changes only with the gates.

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

fn rules(title: &str, path: &str) -> Result<Vec<&'static str>, gates::Finding> {
    let kind = parse_title(title)?;
    let files = [ChangedFile::new(path, 1, 0)];
    Ok(check_paths(&kind, &files, &PathContext::default())
        .into_iter()
        .map(|f| f.rule)
        .collect())
}

#[test]
fn the_pages_server_changes_only_in_a_gates_pr() {
    let path = "e2e/perf/pages-server.ts";
    assert_eq!(rules("gates: x", path).unwrap(), Vec::<&str>::new());
    for title in [
        "registry(stamp): x",
        "app(home): x",
        "docs: x",
        "port(base64-codec): x",
    ] {
        assert_ne!(rules(title, path).unwrap(), Vec::<&str>::new(), "{title}");
    }
    assert_eq!(
        rules("registry(stamp): x", path).unwrap(),
        vec!["gate-file-mixing"]
    );
}

/// The rest of the perf harness stays outside every kind, as before.
#[test]
fn the_rest_of_the_perf_harness_is_no_gate_file() {
    assert_eq!(
        rules("registry(stamp): x", "e2e/perf/measure.ts").unwrap(),
        vec!["pr-paths"]
    );
}
