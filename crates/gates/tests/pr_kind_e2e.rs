//! What the Playwright files under `e2e/` allow each PR kind to change
//! (`docs/quality/gates.md` → "PR kinds"): a `port` its own Tool's spec, a
//! `gates` PR the harness and the shared specs, a `docs` PR a README.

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

const SHARED_SPEC: &str = "e2e/encoding-tools.spec.ts";
const OWN_SPEC: &str = "e2e/hash-generator.spec.ts";
const HARNESS: &str = "e2e/parity/page.ts";
const README: &str = "e2e/parity/README.md";

#[test]
fn a_port_may_change_its_own_tools_spec_and_no_other() {
    assert_eq!(rules("port(hash-generator): x", &[OWN_SPEC]).unwrap(), NONE);
    // A spec named after another Tool, one that several Tools share, the
    // harness and a folder's README are all outside a port's set.
    for path in [
        "e2e/uuid-generator.spec.ts",
        SHARED_SPEC,
        HARNESS,
        README,
        "e2e/parity/hash-generator.spec.ts",
        "e2e/helpers/hash-generator.spec.ts",
        "e2e/hash-generator.spec.ts.bak",
    ] {
        assert_eq!(
            rules("port(hash-generator): x", &[path]).unwrap(),
            vec!["pr-paths"],
            "{path}"
        );
    }
}

#[test]
fn a_shell_may_change_its_proof_tools_spec_and_no_other() {
    let title = "shell(transformer): TransformerShell";
    assert_eq!(
        rules(title, &["crates/tools/hash-generator/src/lib.rs", OWN_SPEC]).unwrap(),
        NONE
    );
    assert_eq!(
        rules(
            title,
            &[
                "crates/tools/hash-generator/src/lib.rs",
                "e2e/uuid-generator.spec.ts"
            ]
        )
        .unwrap(),
        vec!["pr-paths"]
    );
}

#[test]
fn a_gates_pr_changes_the_harness_and_the_shared_specs() {
    assert_eq!(
        rules(
            "gates: x",
            &[
                SHARED_SPEC,
                HARNESS,
                README,
                OWN_SPEC,
                "e2e/perf/measure.ts"
            ]
        )
        .unwrap(),
        NONE
    );
    // Only e2e/, not the rest of the tree: code and a Tool's crate stay out.
    assert_eq!(
        rules("gates: x", &[SHARED_SPEC, "crates/ui/src/lib.rs"]).unwrap(),
        vec!["pr-paths"]
    );
}

#[test]
fn no_other_kind_changes_a_shared_spec_or_the_harness() {
    for title in [
        "docs: x",
        "ui(button): x",
        "registry(stamp): x",
        "app(home): x",
        "worker(typst): x",
        "logic(hash): x",
        "bridge(mermaid): x",
    ] {
        for path in [SHARED_SPEC, HARNESS, OWN_SPEC] {
            assert_eq!(
                rules(title, &[path]).unwrap(),
                vec!["pr-paths"],
                "{title} {path}"
            );
        }
    }
}

#[test]
fn a_gate_file_under_e2e_stays_a_gates_pr() {
    // The harness's gate files do not become changeable by the kinds that may
    // now change their neighbours.
    for gate in [
        "e2e/parity/csp.ts",
        "e2e/parity/a11y-baseline.json",
        "e2e/tsconfig.dioxus.json",
    ] {
        assert_eq!(rules("gates: x", &[gate]).unwrap(), NONE, "{gate}");
        for title in ["port(hash-generator): x", "docs: x"] {
            assert_eq!(
                rules(title, &[gate]).unwrap(),
                vec!["gate-file-mixing"],
                "{title} {gate}"
            );
        }
    }
}

#[test]
fn a_docs_pr_changes_the_readmes_under_e2e_and_no_spec() {
    assert_eq!(
        rules("docs: x", &[README, "e2e/stored-values/README.md"]).unwrap(),
        NONE
    );
    for path in [
        SHARED_SPEC,
        OWN_SPEC,
        HARNESS,
        "e2e/README.md.txt",
        "e2e/parity/readme.md",
    ] {
        assert_eq!(
            rules("docs: x", &[path]).unwrap(),
            vec!["pr-paths"],
            "{path}"
        );
    }
}
