//! Which PR may change the stamper's two gate files (`docs/quality/gates.md` →
//! "Gate files"): the early-fetch script and the download test.

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

fn rules(title: &str, paths: &[&str]) -> Result<Vec<&'static str>, gates::Finding> {
    let kind = parse_title(title)?;
    let files: Vec<ChangedFile> = paths.iter().map(|p| ChangedFile::new(*p, 1, 0)).collect();
    Ok(check_paths(&kind, &files, &PathContext::default())
        .into_iter()
        .map(|f| f.rule)
        .collect())
}

const NONE: Vec<&str> = Vec::new();

/// The early-fetch script's hash is the one inline script the CSP allows, so
/// its bytes change only where the CSP may, though it sits with the stamper.
#[test]
fn the_early_fetch_script_and_the_download_test_change_only_in_a_gates_pr() {
    for path in [
        "scripts/dioxus/wasm-early-fetch.js",
        "e2e/parity/wasm-downloads.spec.ts",
    ] {
        assert_eq!(
            rules("registry(stamp): x", &[path]).unwrap(),
            vec!["gate-file-mixing"],
            "{path}"
        );
        assert_eq!(rules("gates: x", &[path]).unwrap(), NONE, "{path}");
    }
}

/// The rest of the stamper is the registry layer's, as the generator is.
#[test]
fn the_rest_of_the_stamper_is_a_registry_prs() {
    assert_eq!(
        rules(
            "registry(stamp): x",
            &[
                "scripts/dioxus/stamp.ts",
                "scripts/dioxus/stamp-build.spec.ts"
            ]
        )
        .unwrap(),
        NONE
    );
}
